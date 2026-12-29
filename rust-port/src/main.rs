#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod capture;
mod export;
mod logging;
mod model;
mod table;

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use chrono::{DateTime, Local, Utc};
use eframe::egui;
use model::{AppSettings, ArpLogEntry, ArpRow, DeviceChoice, MonitorEvent};

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetDefaultDllDirectories(directory_flags: u32) -> i32;
    fn AddDllDirectory(new_directory: *const u16) -> *mut std::ffi::c_void;
    fn GetLastError() -> u32;
}

#[cfg(target_os = "windows")]
#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBoxW(window: *mut std::ffi::c_void, text: *const u16, caption: *const u16, kind: u32) -> i32;
}

use crate::capture::{CaptureMessage, CaptureWorker};
use crate::logging::ArpLogger;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Events,
    Log,
    Hosts,
    Options,
    About,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HostSortColumn {
    Ip,
    Mac,
}

struct ArpMonitorApp {
    settings: AppSettings,
    log_directory_edit: String,
    devices: Vec<DeviceChoice>,
    selected_device: String,
    page: Page,
    status: String,
    status_error: bool,
    running: bool,
    active_settings: Option<AppSettings>,
    capture: Option<CaptureWorker>,
    capture_rx: Option<Receiver<CaptureMessage>>,
    logger: Option<ArpLogger>,
    rows: HashMap<String, ArpRow>,
    events: VecDeque<MonitorEvent>,
    log_files: Vec<PathBuf>,
    selected_log: Option<PathBuf>,
    log_entries: Vec<ArpLogEntry>,
    event_filter: String,
    event_search: String,
    log_search: String,
    selected_event: Option<usize>,
    selected_host: Option<String>,
    host_sort_column: HostSortColumn,
    host_sort_descending: bool,
    only_multi_ip: bool,
    ip_by_mac: HashMap<String, HashSet<String>>,
    last_activity_by_ip: HashMap<String, DateTime<Utc>>,
    total_arp: u64,
    alert_count: u64,
    last_alert: Option<(String, Instant)>,
    last_evict: Instant,
    notice: Option<(String, bool, Instant)>,
}

impl ArpMonitorApp {
    fn new() -> Self {
        let settings = load_settings();
        let (devices, device_error) = match capture::enumerate_ethernet_interfaces() {
            Ok(devices) => (devices, None),
            Err(error) => (Vec::new(), Some(error)),
        };
        let selected_device = choose_device(&devices, &settings);
        let mut app = Self {
            log_directory_edit: settings.log_directory.clone(),
            settings,
            devices,
            selected_device,
            page: Page::Events,
            status: String::new(),
            status_error: false,
            running: false,
            active_settings: None,
            capture: None,
            capture_rx: None,
            logger: None,
            rows: HashMap::new(),
            events: VecDeque::new(),
            log_files: Vec::new(),
            selected_log: None,
            log_entries: Vec::new(),
            event_filter: "All events".to_owned(),
            event_search: String::new(),
            log_search: String::new(),
            selected_event: None,
            selected_host: None,
            host_sort_column: HostSortColumn::Ip,
            host_sort_descending: false,
            only_multi_ip: false,
            ip_by_mac: HashMap::new(),
            last_activity_by_ip: HashMap::new(),
            total_arp: 0,
            alert_count: 0,
            last_alert: None,
            last_evict: Instant::now(),
            notice: None,
        };
        if let Some(error) = device_error {
            app.set_status(&format!("Failed to enumerate interfaces: {error}"), true);
        } else if app.devices.is_empty() {
            app.set_status("No capture interfaces found. Is Npcap installed?", true);
        } else {
            app.set_status("Ready", false);
        }
        app.refresh_logs();
        app
    }

    fn start_capture(&mut self) {
        let Some(device) = self
            .devices
            .iter()
            .find(|device| device.name == self.selected_device)
            .cloned()
        else {
            self.set_status("Pick a network adapter first.", true);
            return;
        };

        self.apply_numeric_options();
        self.settings.interface_name = device.name.clone();
        if let Err(error) = save_settings(&self.settings) {
            self.set_status(&format!("Could not save settings: {error}"), true);
            return;
        }

        let active_settings = self.settings.clone();
        let logger = match ArpLogger::new(&active_settings) {
            Ok(logger) => logger,
            Err(error) => {
                self.set_status(&format!("Could not create log folder: {error}"), true);
                return;
            }
        };
        let (tx, rx) = mpsc::channel();
        let worker = match CaptureWorker::start(device.clone(), active_settings.promiscuous, tx) {
            Ok(worker) => worker,
            Err(error) => {
                self.set_status(&format!("Failed to start capture: {error}"), true);
                return;
            }
        };

        self.rows.clear();
        self.ip_by_mac.clear();
        self.last_activity_by_ip.clear();
        self.total_arp = 0;
        self.alert_count = 0;
        self.logger = Some(logger);
        self.active_settings = Some(active_settings);
        self.capture = Some(worker);
        self.capture_rx = Some(rx);
        self.running = true;
        self.last_alert = None;
        self.selected_host = None;
        self.set_status(&format!("Capturing on {}", device.display_name), false);
        self.refresh_logs();
    }

    fn stop_capture(&mut self, show_status: bool) {
        if let Some(mut capture) = self.capture.take() {
            capture.stop();
        }
        self.capture_rx = None;
        self.logger = None;
        self.active_settings = None;
        let was_running = self.running;
        self.running = false;
        self.refresh_logs();
        if show_status && was_running {
            self.set_status("Stopped", false);
        }
    }

    fn refresh_interfaces(&mut self) {
        match capture::enumerate_ethernet_interfaces() {
            Ok(devices) => {
                self.devices = devices;
                if !self.devices.iter().any(|device| device.name == self.selected_device) {
                    self.selected_device = choose_device(&self.devices, &self.settings);
                }
                self.set_status(
                    if self.devices.is_empty() {
                        "No capture interfaces found. Is Npcap installed?"
                    } else {
                        "Network adapters refreshed"
                    },
                    self.devices.is_empty(),
                );
            }
            Err(error) => self.set_status(&format!("Failed to enumerate adapters: {error}"), true),
        }
    }

    fn handle_capture_messages(&mut self) {
        let Some(receiver) = self.capture_rx.take() else {
            return;
        };
        let mut stopped = false;
        loop {
            match receiver.try_recv() {
                Ok(CaptureMessage::Packet(packet)) => self.handle_packet(packet),
                Ok(CaptureMessage::Error(error)) => {
                    self.set_status(&format!("Capture failed: {error}"), true);
                    self.notice = Some((
                        format!(
                            "{error}\n\nCheck that Npcap is installed and that ArpMonitor has permission to capture on this adapter."
                        ),
                        true,
                        Instant::now(),
                    ));
                    self.running = false;
                    self.logger = None;
                    self.active_settings = None;
                }
                Ok(CaptureMessage::Stopped) => {
                    stopped = true;
                    break;
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    stopped = true;
                    break;
                }
            }
        }
        if stopped {
            self.capture_rx = None;
            self.capture = None;
            self.logger = None;
            self.active_settings = None;
            self.running = false;
        } else {
            self.capture_rx = Some(receiver);
        }
    }

    fn handle_packet(&mut self, packet: model::ArpPacketEvent) {
        self.total_arp += 1;
        let table_settings = self.active_settings.as_ref().unwrap_or(&self.settings);
        let alert_text = table::ingest(&mut self.rows, &packet, table_settings).unwrap_or_default();
        let alerted = !alert_text.is_empty();
        if alerted {
            self.alert_count += 1;
        }
        if let Some(logger) = self.logger.as_mut() {
            if let Err(error) = logger.log(&packet, &alert_text) {
                self.set_status(&format!("Could not write ARP log: {error}"), true);
            }
        }

        let mut event_type = String::new();
        if alerted && alert_text.starts_with("New") {
            event_type = "New station".to_owned();
        } else if alerted && alert_text.starts_with("MAC changed") {
            event_type = "Changed ethernet address".to_owned();
        }

        if packet.sender_mac != "?" && packet.sender_ip != "?" {
            let ips = self
                .ip_by_mac
                .entry(packet.sender_mac.clone())
                .or_default();
            if ips.insert(packet.sender_ip.clone()) && ips.len() > 1 {
                let mut addresses = ips.iter().cloned().collect::<Vec<_>>();
                addresses.sort();
                self.queue_event(
                    "Ethernet mismatch",
                    &format!(
                        "{} is claiming multiple IP addresses: {}",
                        packet.sender_mac,
                        addresses.join(", ")
                    ),
                    &packet.sender_ip,
                    &packet.sender_mac,
                    packet.timestamp.clone(),
                );
            }
        }

        if !event_type.is_empty() {
            let suffix = if alert_text.is_empty() || alert_text == "New" {
                String::new()
            } else {
                format!(" — {alert_text}")
            };
            self.queue_event(
                &event_type,
                &format!("{} is using {}{suffix}", packet.sender_ip, packet.sender_mac),
                &packet.sender_ip,
                &packet.sender_mac,
                packet.timestamp.clone(),
            );
        } else if self.settings.track_activity
            && self.settings.log_routine_check
            && packet.sender_ip != "?"
        {
            let now = Utc::now();
            let should_log = self
                .last_activity_by_ip
                .get(&packet.sender_ip)
                .is_none_or(|last| now.signed_duration_since(last.clone()).num_seconds() >= 30);
            if should_log {
                self.last_activity_by_ip.insert(packet.sender_ip.clone(), now);
                self.queue_event(
                    "New activity",
                    &format!(
                        "ARP {}: {} ({}) → {}",
                        packet.operation, packet.sender_ip, packet.sender_mac, packet.target_ip
                    ),
                    &packet.sender_ip,
                    &packet.sender_mac,
                    packet.timestamp.clone(),
                );
            }
        }

        if alerted {
            let alert = format!("{alert_text} — {}", packet.sender_ip);
            self.last_alert = Some((alert, Instant::now()));
            if self.settings.play_sound {
                play_alert_sound();
            }
        }
    }

    fn queue_event(&mut self, event_type: &str, details: &str, ip: &str, mac: &str, timestamp: DateTime<Local>) {
        let enabled = match event_type {
            "New activity" => self.settings.track_activity,
            "New station" => self.settings.track_new_station,
            "Changed ethernet address" => self.settings.track_mac_change,
            "Ethernet mismatch" => self.settings.track_mismatch,
            _ => true,
        };
        if !enabled {
            return;
        }
        if let Some(index) = self.selected_event.as_mut() {
            *index += 1;
        }
        self.events.push_front(MonitorEvent {
            timestamp,
            event_type: event_type.to_owned(),
            details: details.to_owned(),
            ip: ip.to_owned(),
            mac: mac.to_owned(),
        });
        while self.events.len() > 5000 {
            self.events.pop_back();
        }
    }

    fn set_status(&mut self, text: &str, error: bool) {
        self.status = text.to_owned();
        self.status_error = error;
    }

    fn apply_numeric_options(&mut self) {
        self.settings.window_minutes = self.settings.window_minutes.clamp(1, 10080);
        self.settings.max_log_size_mb = self.settings.max_log_size_mb.clamp(1, 4096);
        if self.log_directory_edit.trim().is_empty() {
            self.log_directory_edit = r"%LOCALAPPDATA%\ArpMonitor".to_owned();
        }
        self.settings.log_directory = self.log_directory_edit.trim().to_owned();
    }

    fn apply_options(&mut self) {
        self.apply_numeric_options();
        self.settings.interface_name = self.selected_device.clone();
        match save_settings(&self.settings) {
            Ok(()) => {
                self.set_status(
                    if self.running {
                        "Options saved. Capture and log size changes apply after restart."
                    } else {
                        "Options saved."
                    },
                    false,
                );
                self.refresh_logs();
            }
            Err(error) => self.set_status(&format!("Could not save options: {error}"), true),
        }
    }

    fn refresh_logs(&mut self) {
        let directory = self
            .logger
            .as_ref()
            .map(|logger| logger.directory().to_path_buf())
            .unwrap_or_else(|| logging::expand_log_directory(&self.settings.log_directory));
        match logging::list_log_files(&directory) {
            Ok(files) => {
                let previous = self.selected_log.clone();
                self.log_files = files;
                self.selected_log = previous
                    .filter(|path| self.log_files.contains(path))
                    .or_else(|| self.log_files.first().cloned());
                self.load_selected_log();
            }
            Err(error) => self.set_status(&format!("Could not list log files: {error}"), true),
        }
    }

    fn load_selected_log(&mut self) {
        self.log_entries = match self.selected_log.as_ref() {
            Some(path) => match logging::load_log_entries(path) {
                Ok(entries) => entries,
                Err(error) => {
                    self.set_status(&format!("Could not read log: {error}"), true);
                    Vec::new()
                }
            },
            None => Vec::new(),
        };
    }

    fn resolve_notice(&mut self) {
        if let Some((_, _, created)) = &self.notice {
            if created.elapsed() > Duration::from_secs(12) {
                self.notice = None;
            }
        }
    }

    fn show_top_bar(&mut self, ui: &mut egui::Ui) {
        let mut start = false;
        let mut stop = false;
        let mut refresh = false;
        egui::Frame::new()
            .fill(egui::Color32::WHITE)
            .inner_margin(12.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Network adapter").color(egui::Color32::from_rgb(102, 115, 135)));
                    let selected_label = self
                        .devices
                        .iter()
                        .find(|device| device.name == self.selected_device)
                        .map(|device| device.display_name.as_str())
                        .unwrap_or("No adapters found");
                    egui::ComboBox::from_id_salt("capture_adapter")
                        .width(310.0)
                        .selected_text(selected_label)
                        .show_ui(ui, |ui| {
                            for device in &self.devices {
                                ui.selectable_value(
                                    &mut self.selected_device,
                                    device.name.clone(),
                                    device.display_name.clone(),
                                );
                            }
                        });
                    if ui
                        .add_enabled(!self.running && !self.devices.is_empty(), egui::Button::new("Start monitoring"))
                        .clicked()
                    {
                        start = true;
                    }
                    if ui.add_enabled(self.running, egui::Button::new("Stop")).clicked() {
                        stop = true;
                    }
                    let refresh_button = ui.add_sized([30.0, 28.0], egui::Button::new(""));
                    paint_refresh_icon(
                        ui.painter(),
                        refresh_button.rect.center(),
                        egui::Color32::from_rgb(58, 72, 92),
                    );
                    if refresh_button.on_hover_text("Refresh network adapters").clicked() {
                        refresh = true;
                    }
                });
            });
        if start {
            self.start_capture();
        }
        if stop {
            self.stop_capture(true);
        }
        if refresh {
            self.refresh_interfaces();
        }
    }

    fn show_navigation(&mut self, ui: &mut egui::Ui) {
        egui::Frame::new()
            .fill(egui::Color32::from_rgb(234, 243, 250))
            .inner_margin(12.0)
            .show(ui, |ui| {
                ui.add_space(8.0);
                ui.label(egui::RichText::new("ArpMonitor").size(19.0).strong().color(egui::Color32::from_rgb(33, 50, 75)));
                ui.add_space(20.0);
                for (page, title) in [
                    (Page::Events, "Events"),
                    (Page::Log, "ARP Log"),
                    (Page::Hosts, "IP - MAC"),
                    (Page::Options, "Options"),
                    (Page::About, "About"),
                ] {
                    let selected = self.page == page;
                    let text = egui::RichText::new(format!("    {title}"))
                        .color(egui::Color32::from_rgb(44, 57, 75));
                    let fill = if selected {
                        egui::Color32::from_rgb(220, 234, 245)
                    } else {
                        egui::Color32::TRANSPARENT
                    };
                    let response = ui.add_sized(
                        [144.0, 36.0],
                        egui::Button::new(text).fill(fill).stroke(egui::Stroke::NONE),
                    );
                    paint_navigation_icon(
                        ui.painter(),
                        page,
                        response.rect.left_center() + egui::vec2(18.0, 0.0),
                        egui::Color32::from_rgb(44, 57, 75),
                    );
                    if response.clicked() {
                        self.page = page;
                        if page == Page::Log {
                            self.refresh_logs();
                        }
                    }
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        let color = if self.status_error {
                            egui::Color32::from_rgb(222, 74, 58)
                        } else if self.running {
                            egui::Color32::from_rgb(47, 165, 90)
                        } else {
                            egui::Color32::GRAY
                        };
                        paint_status_dot(ui, color);
                        ui.label(egui::RichText::new(if self.running { "Monitoring" } else { "Stopped" }).small());
                    });
                });
            });
    }

    fn show_header(&self, ui: &mut egui::Ui, title: &str) {
        ui.horizontal(|ui| {
            ui.heading(title);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new(format!(
                    "ARP: {}   |   Hosts: {}   |   Alerts: {}",
                    self.total_arp,
                    self.rows.len(),
                    self.alert_count
                )).color(egui::Color32::from_rgb(102, 115, 135)));
            });
        });
        ui.separator();
    }

    fn show_events(&mut self, ui: &mut egui::Ui) {
        self.show_header(ui, "Events");
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("event_filter")
                .selected_text(&self.event_filter)
                .show_ui(ui, |ui| {
                    for filter in [
                        "All events",
                        "New activity",
                        "New station",
                        "Changed ethernet address",
                        "Ethernet mismatch",
                    ] {
                        ui.selectable_value(&mut self.event_filter, filter.to_owned(), filter);
                    }
                });
            ui.add_sized([220.0, 24.0], egui::TextEdit::singleline(&mut self.event_search).hint_text("Search IP, MAC, or details"));
            if ui.button("Clear events").clicked() {
                self.events.clear();
                self.selected_event = None;
            }
            if ui.button("Copy selected").clicked() {
                self.copy_selected_event();
            }
            if ui.button("Copy IP").clicked() {
                self.copy_selected_event_ip();
            }
            if ui.button("Info").clicked() {
                self.show_selected_event_info();
            }
        });
        ui.add_space(4.0);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            egui::Grid::new("events_table").striped(true).min_col_width(90.0).show(ui, |ui| {
                ui.strong("Date / time");
                ui.strong("Type");
                ui.strong("Details");
                ui.end_row();
                let search = self.event_search.trim().to_lowercase();
                for index in 0..self.events.len() {
                    let Some(event) = self.events.get(index) else { continue };
                    if self.event_filter != "All events" && event.event_type != self.event_filter {
                        continue;
                    }
                    let haystack = format!("{} {} {} {}", event.event_type, event.details, event.ip, event.mac).to_lowercase();
                    if !search.is_empty() && !haystack.contains(&search) {
                        continue;
                    }
                    let selected = self.selected_event == Some(index);
                    if ui.selectable_label(selected, event.timestamp.format("%Y-%m-%d %H:%M:%S").to_string()).clicked() {
                        self.selected_event = Some(index);
                    }
                    if ui.selectable_label(selected, &event.event_type).clicked() {
                        self.selected_event = Some(index);
                    }
                    if ui.selectable_label(selected, &event.details).clicked() {
                        self.selected_event = Some(index);
                    }
                    ui.end_row();
                }
            });
        });
    }

    fn show_log(&mut self, ui: &mut egui::Ui) {
        self.show_header(ui, "ARP Log");
        ui.horizontal(|ui| {
            ui.label("Log file");
            let selected_text = self
                .selected_log
                .as_ref()
                .and_then(|path| path.file_name())
                .and_then(|name| name.to_str())
                .unwrap_or("No log files");
            let mut selection_changed = false;
            egui::ComboBox::from_id_salt("log_file")
                .width(250.0)
                .selected_text(selected_text)
                .show_ui(ui, |ui| {
                    for path in &self.log_files {
                        let label = path.file_name().and_then(|name| name.to_str()).unwrap_or("log file");
                        if ui.selectable_value(&mut self.selected_log, Some(path.clone()), label).changed() {
                            selection_changed = true;
                        }
                    }
                });
            ui.add_sized([220.0, 24.0], egui::TextEdit::singleline(&mut self.log_search).hint_text("Search selected log"));
            if ui.button("Open log folder").clicked() {
                self.open_log_folder();
            }
            if ui.button("Refresh").clicked() {
                self.refresh_logs();
            }
            if selection_changed {
                self.load_selected_log();
            }
        });
        ui.add_space(5.0);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            egui::Grid::new("log_table").striped(true).min_col_width(90.0).show(ui, |ui| {
                ui.strong("Date / time");
                ui.strong("Type");
                ui.strong("Details");
                ui.end_row();
                let search = self.log_search.trim().to_lowercase();
                for entry in &self.log_entries {
                    let haystack = format!("{} {} {}", entry.event_type, entry.details, entry.raw_line).to_lowercase();
                    if !search.is_empty() && !haystack.contains(&search) {
                        continue;
                    }
                    ui.label(entry.timestamp.format("%Y-%m-%d %H:%M:%S%.3f").to_string());
                    ui.label(&entry.event_type);
                    ui.label(&entry.details);
                    ui.end_row();
                }
            });
        });
    }

    fn host_sort_heading(&self, column: HostSortColumn, title: &str) -> String {
        if self.host_sort_column != column {
            title.to_owned()
        } else if self.host_sort_descending {
            format!("{title} (desc)")
        } else {
            format!("{title} (asc)")
        }
    }

    fn toggle_host_sort(&mut self, column: HostSortColumn) {
        if self.host_sort_column == column {
            self.host_sort_descending = !self.host_sort_descending;
        } else {
            self.host_sort_column = column;
            self.host_sort_descending = false;
        }
    }

    fn show_hosts(&mut self, ui: &mut egui::Ui) {
        self.show_header(ui, "IP - MAC");
        let mut clear = false;
        let mut delete_selected = false;
        let mut copy_ip = false;
        let mut copy_mac = false;
        let mut show_info = false;
        let mut save_snapshot = false;
        ui.horizontal(|ui| {
            ui.label(format!("Known IP / MAC pairs: {}", self.rows.len()));
            ui.checkbox(&mut self.only_multi_ip, "Show only MAC addresses with several IP addresses");
            if ui.button("Save snapshot…").clicked() {
                save_snapshot = true;
            }
            if ui.add_enabled(!self.rows.is_empty(), egui::Button::new("Clear table")).clicked() {
                clear = true;
            }
            if ui.button("Copy IP").clicked() {
                copy_ip = true;
            }
            if ui.button("Copy MAC").clicked() {
                copy_mac = true;
            }
            if ui.button("Info").clicked() {
                show_info = true;
            }
            if ui.button("Delete selected").clicked() {
                delete_selected = true;
            }
        });
        ui.add_space(4.0);
        let mut rows = self.rows.values().cloned().collect::<Vec<_>>();
        let sort_column = self.host_sort_column;
        let descending = self.host_sort_descending;
        rows.sort_by(|left, right| {
            let primary = match sort_column {
                HostSortColumn::Ip => compare_ip_addresses(&left.ip_address, &right.ip_address),
                HostSortColumn::Mac => left
                    .mac_address
                    .to_ascii_lowercase()
                    .cmp(&right.mac_address.to_ascii_lowercase()),
            };
            let primary = if descending { primary.reverse() } else { primary };
            primary.then_with(|| compare_ip_addresses(&left.ip_address, &right.ip_address))
        });
        let ip_heading = self.host_sort_heading(HostSortColumn::Ip, "IP");
        let mac_heading = self.host_sort_heading(HostSortColumn::Mac, "MAC");
        egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
            egui::Grid::new("hosts_table").striped(true).min_col_width(80.0).show(ui, |ui| {
                if ui.button(&ip_heading).clicked() {
                    self.toggle_host_sort(HostSortColumn::Ip);
                }
                if ui.button(&mac_heading).clicked() {
                    self.toggle_host_sort(HostSortColumn::Mac);
                }
                for title in ["Last update", "Last scanning", "Packets / alerts"] {
                    ui.strong(title);
                }
                ui.end_row();
                for row in &rows {
                    if self.only_multi_ip
                        && self.rows.values().filter(|other| other.mac_address.eq_ignore_ascii_case(&row.mac_address)).count() < 2
                    {
                        continue;
                    }
                    let selected = self.selected_host.as_deref() == Some(row.ip_address.as_str());
                    if ui.selectable_label(selected, &row.ip_address).clicked() {
                        self.selected_host = Some(row.ip_address.clone());
                    }
                    if ui.selectable_label(selected, &row.mac_address).clicked() {
                        self.selected_host = Some(row.ip_address.clone());
                    }
                    ui.label(row.last_seen.format("%Y-%m-%d %H:%M:%S").to_string());
                    ui.label(row.last_seen.format("%Y-%m-%d %H:%M:%S").to_string());
                    let count = if row.alert.is_empty() {
                        row.packet_count.to_string()
                    } else {
                        format!("{}  •  {}", row.packet_count, row.alert)
                    };
                    ui.label(count).on_hover_text(&row.alert_detail);
                    ui.end_row();
                }
            });
        });
        if clear {
            self.rows.clear();
            self.alert_count = 0;
            self.selected_host = None;
        }
        if delete_selected {
            if let Some(ip) = self.selected_host.take() {
                self.rows.remove(&ip);
            }
        }
        if copy_ip {
            if let Some(row) = self.selected_host.as_ref().and_then(|ip| self.rows.get(ip)) {
                copy_to_clipboard(&row.ip_address);
            }
        }
        if copy_mac {
            if let Some(row) = self.selected_host.as_ref().and_then(|ip| self.rows.get(ip)) {
                copy_to_clipboard(&row.mac_address);
            }
        }
        if show_info {
            self.show_selected_host_info();
        }
        if save_snapshot {
            self.save_snapshot();
        }
    }

    fn show_options(&mut self, ui: &mut egui::Ui) {
        self.show_header(ui, "Options");
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.set_max_width(900.0);
            ui.strong("Network adapters");
            let selected_label = self
                .devices
                .iter()
                .find(|device| device.name == self.selected_device)
                .map(|device| device.display_name.as_str())
                .unwrap_or("No adapters found");
            egui::ComboBox::from_id_salt("options_adapter")
                .width(440.0)
                .selected_text(selected_label)
                .show_ui(ui, |ui| {
                    for device in &self.devices {
                        ui.selectable_value(
                            &mut self.selected_device,
                            device.name.clone(),
                            device.display_name.clone(),
                        );
                    }
                });
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.settings.promiscuous, "Capture in promiscuous mode");
                ui.label("Keep hosts seen within (minutes)");
                ui.add(egui::DragValue::new(&mut self.settings.window_minutes).range(1..=10080));
                ui.checkbox(&mut self.settings.include_link_local, "Include 169.254.x.x addresses");
            });
            ui.add_space(10.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.strong("ARP log");
                ui.horizontal(|ui| {
                    ui.label("Maximum file size (MB)");
                    ui.add(egui::DragValue::new(&mut self.settings.max_log_size_mb).range(1..=4096));
                });
                ui.horizontal(|ui| {
                    ui.add_sized([550.0, 24.0], egui::TextEdit::singleline(&mut self.log_directory_edit));
                    if ui.button("Browse…").clicked() {
                        let initial = logging::expand_log_directory(&self.log_directory_edit);
                        if let Some(folder) = rfd::FileDialog::new().set_directory(initial).pick_folder() {
                            self.log_directory_edit = folder.to_string_lossy().into_owned();
                        }
                    }
                });
            });
            ui.add_space(10.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.strong("Events");
                ui.checkbox(&mut self.settings.track_activity, "New activity");
                ui.checkbox(&mut self.settings.track_new_station, "New station");
                ui.checkbox(&mut self.settings.track_mac_change, "Changed ethernet address");
                ui.checkbox(&mut self.settings.track_mismatch, "Ethernet mismatch");
                ui.checkbox(&mut self.settings.log_routine_check, "Record routine ARP packets in event log");
                ui.checkbox(&mut self.settings.show_popup_balloon, "Show alert in status bar");
                ui.checkbox(&mut self.settings.play_sound, "Play sound for alerts");
            });
            ui.add_space(12.0);
            if ui.button("Apply options").clicked() {
                self.apply_options();
            }
        });
    }

    fn show_about(&mut self, ui: &mut egui::Ui) {
        self.show_header(ui, "About");
        ui.add_space(20.0);
        ui.heading("ArpMonitor");
        ui.label(egui::RichText::new("ARP activity and IP-to-MAC monitoring for Windows").size(15.0).color(egui::Color32::from_rgb(102, 115, 135)));
        ui.add_space(20.0);
        ui.label("ArpMonitor listens for ARP packets on the selected network adapter, keeps a live table of observed IP and MAC addresses, and records activity to daily log files.");
        ui.add_space(14.0);
        ui.label(format!(
            "Version {}.{}",
            env!("CARGO_PKG_VERSION_MAJOR"),
            env!("CARGO_PKG_VERSION_MINOR")
        ));
        ui.add_space(8.0);
        ui.label("Packet capture requires Npcap and may require running ArpMonitor as Administrator.");
        ui.add_space(8.0);
        ui.label("Source code is licensed under GPL-3.0-only. See the project LICENSE and THIRD-PARTY-NOTICES.md files.");
    }

    fn copy_selected_event(&mut self) {
        if let Some(event) = self.selected_event.and_then(|index| self.events.get(index)) {
            copy_to_clipboard(&format!(
                "{}\t{}\t{}\t{}\t{}",
                event.timestamp.format("%Y-%m-%d %H:%M:%S"),
                event.event_type,
                event.ip,
                event.mac,
                event.details
            ));
        }
    }

    fn copy_selected_event_ip(&mut self) {
        if let Some(event) = self.selected_event.and_then(|index| self.events.get(index)) {
            copy_to_clipboard(&event.ip);
        }
    }

    fn show_selected_host_info(&mut self) {
        if let Some(row) = self.selected_host.as_ref().and_then(|ip| self.rows.get(ip)) {
            self.notice = Some((
                format!(
                    "IP address: {}\nMAC address: {}\nFirst seen: {}\nLast update: {}\nPackets: {}\nAlert: {}\n{}",
                    row.ip_address,
                    row.mac_address,
                    row.first_seen.format("%Y-%m-%d %H:%M:%S"),
                    row.last_seen.format("%Y-%m-%d %H:%M:%S"),
                    row.packet_count,
                    if row.alert.is_empty() { "None" } else { &row.alert },
                    row.alert_detail
                ),
                false,
                Instant::now(),
            ));
        }
    }

    fn show_selected_event_info(&mut self) {
        if let Some(event) = self.selected_event.and_then(|index| self.events.get(index)) {
            self.notice = Some((
                format!(
                    "IP address: {}\nMAC address: {}\nEvent: {}\nTime: {}\n\n{}",
                    event.ip,
                    event.mac,
                    event.event_type,
                    event.timestamp.format("%Y-%m-%d %H:%M:%S"),
                    event.details
                ),
                false,
                Instant::now(),
            ));
        }
    }

    fn save_snapshot(&mut self) {
        if self.rows.is_empty() {
            self.notice = Some(("No data to save — start capture first.".to_owned(), false, Instant::now()));
            return;
        }
        let filename = format!("arp-snapshot-{}", Local::now().format("%Y%m%d-%H%M%S"));
        let Some(path) = rfd::FileDialog::new()
            .set_title("Save ARP snapshot")
            .set_file_name(&filename)
            .add_filter("Plain text", &["txt"])
            .save_file()
        else {
            return;
        };
        let rows = self.rows.values().cloned().collect::<Vec<_>>();
        match export::write_snapshot(&path, &rows, self.alert_count) {
            Ok(()) => self.set_status(&format!("Saved snapshot: {}", path.display()), false),
            Err(error) => self.notice = Some((format!("Failed to save snapshot: {error}"), true, Instant::now())),
        }
    }

    fn open_log_folder(&mut self) {
        let directory = self
            .logger
            .as_ref()
            .map(|logger| logger.directory().to_path_buf())
            .unwrap_or_else(|| logging::expand_log_directory(&self.settings.log_directory));
        if let Err(error) = std::fs::create_dir_all(&directory) {
            self.set_status(&format!("Could not open log folder: {error}"), true);
            return;
        }
        #[cfg(target_os = "windows")]
        let result = std::process::Command::new("explorer.exe").arg(&directory).spawn();
        #[cfg(not(target_os = "windows"))]
        let result = std::process::Command::new("xdg-open").arg(&directory).spawn();
        if let Err(error) = result {
            self.set_status(&format!("Could not open log folder: {error}"), true);
        }
    }

    fn show_notice(&mut self, ctx: &egui::Context) {
        if let Some((message, is_error, _)) = &self.notice {
            let message = message.clone();
            let is_error = *is_error;
            egui::Window::new(if is_error { "ArpMonitor — error" } else { "ArpMonitor" })
                .collapsible(false)
                .resizable(true)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(message);
                    if ui.button("OK").clicked() {
                        self.notice = None;
                    }
                });
        }
    }
}

impl eframe::App for ArpMonitorApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_capture_messages();
        self.resolve_notice();
        if self.running && self.last_evict.elapsed() >= Duration::from_secs(30) {
            let window_minutes = self
                .active_settings
                .as_ref()
                .map(|settings| settings.window_minutes)
                .unwrap_or(self.settings.window_minutes);
            table::evict_stale(&mut self.rows, window_minutes);
            self.last_evict = Instant::now();
        }
        if self.running && self.settings.show_popup_balloon {
            if let Some((alert, timestamp)) = &self.last_alert {
                if timestamp.elapsed() < Duration::from_secs(5) {
                    self.status = format!("Alert: {alert}");
                    self.status_error = false;
                } else if !self.status_error {
                    if let Some(device) = self.devices.iter().find(|device| device.name == self.selected_device) {
                        self.status = format!("Capturing on {}", device.display_name);
                    }
                }
            }
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(egui::Color32::from_rgb(246, 248, 251)).inner_margin(14.0))
            .show(ui, |ui| {
                self.show_top_bar(ui);
                ui.add_space(8.0);
                let body_size = ui.available_size();
                let content_height = (body_size.y - 38.0).max(0.0);
                ui.allocate_ui_with_layout(
                    egui::vec2(body_size.x, content_height),
                    egui::Layout::left_to_right(egui::Align::Min),
                    |ui| {
                        let nav_height = ui.available_height();
                        ui.allocate_ui_with_layout(
                            egui::vec2(170.0, nav_height),
                            egui::Layout::top_down(egui::Align::Min),
                            |nav_ui| self.show_navigation(nav_ui),
                        );
                        ui.add_space(12.0);
                        let page_size = ui.available_size();
                        ui.allocate_ui_with_layout(
                            page_size,
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                egui::Frame::new()
                                    .fill(egui::Color32::WHITE)
                                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(220, 226, 234)))
                                    .inner_margin(12.0)
                                    .corner_radius(egui::CornerRadius::same(8))
                                    .show(ui, |ui| match self.page {
                                        Page::Events => self.show_events(ui),
                                        Page::Log => self.show_log(ui),
                                        Page::Hosts => self.show_hosts(ui),
                                        Page::Options => self.show_options(ui),
                                        Page::About => self.show_about(ui),
                                    });
                            },
                        );
                    },
                );
                egui::Frame::new()
                    .fill(egui::Color32::WHITE)
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let color = if self.status_error {
                                egui::Color32::from_rgb(222, 74, 58)
                            } else if self.running {
                                egui::Color32::from_rgb(47, 165, 90)
                            } else {
                                egui::Color32::GRAY
                            };
                            paint_status_dot(ui, color);
                            ui.label(&self.status);
                        });
                    });
            });
        self.show_notice(&ctx);
        ctx.request_repaint_after(Duration::from_millis(self.settings.ui_refresh_ms.clamp(100, 2000)));
    }
}

fn compare_ip_addresses(left: &str, right: &str) -> std::cmp::Ordering {
    match (
        left.parse::<std::net::Ipv4Addr>(),
        right.parse::<std::net::Ipv4Addr>(),
    ) {
        (Ok(left), Ok(right)) => left.cmp(&right),
        _ => left.cmp(right),
    }
}

fn paint_navigation_icon(painter: &egui::Painter, page: Page, center: egui::Pos2, color: egui::Color32) {
    let stroke = egui::Stroke::new(1.6, color);
    match page {
        Page::Events => {
            painter.circle_stroke(center, 6.0, stroke);
            painter.line_segment([center, center + egui::vec2(0.0, -3.2)], stroke);
            painter.line_segment([center, center + egui::vec2(2.8, 2.0)], stroke);
        }
        Page::Log => {
            for y in [-5.0, 0.0, 5.0] {
                painter.circle_filled(center + egui::vec2(-5.5, y), 0.9, color);
                painter.line_segment(
                    [center + egui::vec2(-2.5, y), center + egui::vec2(6.0, y)],
                    stroke,
                );
            }
        }
        Page::Hosts => {
            let top_left = center + egui::vec2(-5.0, -4.0);
            let top_right = center + egui::vec2(5.0, -4.0);
            let bottom = center + egui::vec2(0.0, 5.0);
            painter.line_segment([top_left, bottom], stroke);
            painter.line_segment([top_right, bottom], stroke);
            painter.circle_filled(top_left, 2.0, egui::Color32::WHITE);
            painter.circle_filled(top_right, 2.0, egui::Color32::WHITE);
            painter.circle_filled(bottom, 2.0, egui::Color32::WHITE);
            painter.circle_stroke(top_left, 2.0, stroke);
            painter.circle_stroke(top_right, 2.0, stroke);
            painter.circle_stroke(bottom, 2.0, stroke);
        }
        Page::Options => {
            for (y, knob_x) in [(-5.0, -1.5), (0.0, 2.5), (5.0, -3.0)] {
                painter.line_segment(
                    [center + egui::vec2(-6.0, y), center + egui::vec2(6.0, y)],
                    stroke,
                );
                let knob = center + egui::vec2(knob_x, y);
                painter.circle_filled(knob, 2.0, egui::Color32::WHITE);
                painter.circle_stroke(knob, 2.0, stroke);
            }
        }
        Page::About => {
            painter.circle_stroke(center, 6.0, stroke);
            painter.circle_filled(center + egui::vec2(0.0, -3.2), 1.0, color);
            painter.line_segment(
                [center + egui::vec2(0.0, -0.8), center + egui::vec2(0.0, 3.6)],
                stroke,
            );
        }
    }
}

fn paint_refresh_icon(painter: &egui::Painter, center: egui::Pos2, color: egui::Color32) {
    let stroke = egui::Stroke::new(1.7, color);
    painter.circle_stroke(center, 5.5, stroke);
    painter.line_segment(
        [center + egui::vec2(1.2, -5.2), center + egui::vec2(5.2, -5.0)],
        stroke,
    );
    painter.line_segment(
        [center + egui::vec2(5.2, -5.0), center + egui::vec2(4.0, -1.5)],
        stroke,
    );
}

fn paint_status_dot(ui: &mut egui::Ui, color: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 3.2, color);
}

fn main() -> eframe::Result {
    #[cfg(target_os = "windows")]
    if let Err(error) = configure_npcap_dll_search_path() {
        show_startup_error(&error);
        return Ok(());
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ArpMonitor")
            .with_icon(load_app_icon())
            .with_inner_size([1160.0, 760.0])
            .with_min_inner_size([920.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "ArpMonitor",
        options,
        Box::new(|creation_context| {
            creation_context.egui_ctx.set_visuals(egui::Visuals::light());
            Ok(Box::new(ArpMonitorApp::new()))
        }),
    )
}

fn load_app_icon() -> egui::IconData {
    let image = image::load_from_memory_with_format(
        include_bytes!("../../app.ico"),
        image::ImageFormat::Ico,
    )
    .expect("the built-in ArpMonitor icon must be a valid ICO file")
    .into_rgba8();
    egui::IconData {
        width: image.width(),
        height: image.height(),
        rgba: image.into_raw(),
    }
}

#[cfg(target_os = "windows")]
fn configure_npcap_dll_search_path() -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;

    const LOAD_LIBRARY_SEARCH_DEFAULT_DIRS: u32 = 0x0000_1000;
    let windows_directory = std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let npcap_directory = windows_directory.join("System32").join("Npcap");
    if !npcap_directory.join("wpcap.dll").is_file() {
        return Err(format!(
            "Npcap's runtime DLL was not found in {}. Install Npcap, then reopen ArpMonitor.",
            npcap_directory.display()
        ));
    }

    let directory: Vec<u16> = npcap_directory.as_os_str().encode_wide().chain(Some(0)).collect();
    unsafe {
        if SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_DEFAULT_DIRS) == 0 {
            return Err(format!(
                "Windows could not configure the DLL search path (error {}).",
                GetLastError()
            ));
        }
        if AddDllDirectory(directory.as_ptr()).is_null() {
            return Err(format!(
                "Windows could not add {} to the DLL search path (error {}).",
                npcap_directory.display(),
                GetLastError()
            ));
        }
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn show_startup_error(message: &str) {
    use std::os::windows::ffi::OsStrExt;

    let message: Vec<u16> = std::ffi::OsStr::new(message).encode_wide().chain(Some(0)).collect();
    let title: Vec<u16> = std::ffi::OsStr::new("ArpMonitor startup error")
        .encode_wide()
        .chain(Some(0))
        .collect();
    unsafe {
        MessageBoxW(std::ptr::null_mut(), message.as_ptr(), title.as_ptr(), 0x0000_0010);
    }
}

fn choose_device(devices: &[DeviceChoice], settings: &AppSettings) -> String {
    devices
        .iter()
        .find(|device| device.name == settings.interface_name)
        .or_else(|| {
            devices.iter().find(|device| {
                device
                    .display_name
                    .to_lowercase()
                    .contains(&settings.auto_select_interface_substring.to_lowercase())
            })
        })
        .or_else(|| devices.first())
        .map(|device| device.name.clone())
        .unwrap_or_default()
}

fn load_settings() -> AppSettings {
    let user_settings = settings_path();
    let source = if user_settings.exists() {
        Some(user_settings)
    } else {
        std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|parent| parent.join("appsettings.json")))
    };
    source
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|contents| serde_json::from_str(&contents).ok())
        .unwrap_or_default()
}

fn save_settings(settings: &AppSettings) -> Result<(), String> {
    let path = settings_path();
    let directory = path.parent().ok_or_else(|| "Settings path has no parent folder".to_owned())?;
    std::fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    let contents = serde_json::to_string_pretty(settings).map_err(|error| error.to_string())?;
    std::fs::write(path, contents).map_err(|error| error.to_string())
}

fn settings_path() -> PathBuf {
    let local_app_data = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    local_app_data.join("ArpMonitor").join("appsettings.json")
}

fn copy_to_clipboard(text: &str) {
    if let Ok(mut clipboard) = arboard::Clipboard::new() {
        let _ = clipboard.set_text(text.to_owned());
    }
}

#[cfg(target_os = "windows")]
#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBeep(kind: u32) -> i32;
}

fn play_alert_sound() {
    #[cfg(target_os = "windows")]
    unsafe {
        let _ = MessageBeep(0x0000_0030);
    }
}
