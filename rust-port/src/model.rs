use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug)]
pub struct ArpPacketEvent {
    pub timestamp: DateTime<Local>,
    pub operation: String,
    pub sender_ip: String,
    pub sender_mac: String,
    pub target_ip: String,
    pub target_mac: String,
}

#[derive(Clone, Debug)]
pub struct ArpRow {
    pub ip_address: String,
    pub mac_address: String,
    pub first_seen: DateTime<Local>,
    pub last_seen: DateTime<Local>,
    pub last_seen_utc: DateTime<chrono::Utc>,
    pub packet_count: u64,
    pub alert: String,
    pub alert_detail: String,
}

impl ArpRow {
    pub fn has_alert(&self) -> bool {
        !self.alert.is_empty()
    }
}

#[derive(Clone, Debug)]
pub struct MonitorEvent {
    pub timestamp: DateTime<Local>,
    pub event_type: String,
    pub details: String,
    pub ip: String,
    pub mac: String,
}

#[derive(Clone, Debug)]
pub struct ArpLogEntry {
    pub timestamp: DateTime<Local>,
    pub event_type: String,
    pub details: String,
    pub raw_line: String,
}

#[derive(Clone, Debug)]
pub struct DeviceChoice {
    pub name: String,
    pub display_name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
#[serde(rename_all = "PascalCase")]
pub struct AppSettings {
    pub window_minutes: i64,
    pub ui_refresh_ms: u64,
    pub max_log_size_mb: u64,
    pub log_directory: String,
    pub auto_select_interface_substring: String,
    pub interface_name: String,
    pub promiscuous: bool,
    pub include_link_local: bool,
    pub track_activity: bool,
    pub track_new_station: bool,
    pub track_mac_change: bool,
    pub track_mismatch: bool,
    pub log_routine_check: bool,
    pub show_popup_balloon: bool,
    pub play_sound: bool,
}

impl AppSettings {
    pub fn defaults() -> Self {
        Self {
            window_minutes: 30,
            ui_refresh_ms: 250,
            max_log_size_mb: 50,
            log_directory: r"%LOCALAPPDATA%\ArpMonitor".to_owned(),
            auto_select_interface_substring: "Ethernet".to_owned(),
            interface_name: String::new(),
            promiscuous: true,
            include_link_local: false,
            track_activity: true,
            track_new_station: true,
            track_mac_change: true,
            track_mismatch: true,
            log_routine_check: true,
            show_popup_balloon: true,
            play_sound: false,
        }
    }
}

impl Default for AppSettings {
    fn default() -> Self {
        Self::defaults()
    }
}
