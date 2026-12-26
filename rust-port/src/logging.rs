use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, TimeZone};

use crate::model::{AppSettings, ArpLogEntry, ArpPacketEvent};

pub struct ArpLogger {
    directory: PathBuf,
    max_file_bytes: u64,
    active_day: Option<NaiveDate>,
    active_path: Option<PathBuf>,
    writer: Option<File>,
}

impl ArpLogger {
    pub fn new(settings: &AppSettings) -> Result<Self, String> {
        let directory = expand_log_directory(&settings.log_directory);
        fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
        Ok(Self {
            directory,
            max_file_bytes: settings.max_log_size_mb.clamp(1, 4096) * 1024 * 1024,
            active_day: None,
            active_path: None,
            writer: None,
        })
    }

    pub fn directory(&self) -> &Path {
        &self.directory
    }

    pub fn log(&mut self, packet: &ArpPacketEvent, alert: &str) -> Result<(), String> {
        let day = packet.timestamp.date_naive();
        let line = format_log_line(packet, alert);
        let line_bytes = line.len() as u64 + 2;
        if self.active_day != Some(day) || self.writer.is_none() {
            self.open_segment(day, true)?;
        } else if let Some(path) = self.active_path.as_ref() {
            let current_size = fs::metadata(path).map(|meta| meta.len()).unwrap_or(0);
            if current_size > 0 && current_size + line_bytes > self.max_file_bytes {
                self.open_segment(day, false)?;
            }
        }
        let writer = self.writer.as_mut().expect("logger writer is open");
        writer
            .write_all(line.as_bytes())
            .and_then(|()| writer.write_all(b"\r\n"))
            .map_err(|error| error.to_string())?;
        writer.flush().map_err(|error| error.to_string())
    }

    fn open_segment(&mut self, day: NaiveDate, append_available: bool) -> Result<(), String> {
        self.writer = None;
        let base = format!("log-{}", day.format("%Y%m%d"));
        let mut segment = 1u32;
        loop {
            let filename = if segment == 1 {
                format!("{base}.txt")
            } else {
                format!("{base}-{segment}.txt")
            };
            let path = self.directory.join(filename);
            let exists = path.exists();
            let file_size = fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0);
            if !exists || (append_available && file_size < self.max_file_bytes) {
                let file = OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&path)
                    .map_err(|error| error.to_string())?;
                self.active_day = Some(day);
                self.active_path = Some(path);
                self.writer = Some(file);
                return Ok(());
            }
            segment += 1;
        }
    }
}

pub fn expand_log_directory(value: &str) -> PathBuf {
    let local_app_data = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| {
        std::env::var("USERPROFILE")
            .map(|home| format!("{home}\\AppData\\Local"))
            .unwrap_or_else(|_| ".".to_owned())
    });
    PathBuf::from(value.replace("%LOCALAPPDATA%", &local_app_data))
}

fn format_log_line(packet: &ArpPacketEvent, alert: &str) -> String {
    let operation = match packet.operation.as_str() {
        "Request" => "REQ",
        "Response" => "RSP",
        _ => "?? ",
    };
    let alert_suffix = if alert.is_empty() {
        String::new()
    } else {
        format!(" | {alert}")
    };
    format!(
        "{} {operation} {} ({}) -> {} ({}){alert_suffix}",
        packet.timestamp.format("%Y-%m-%d %H:%M:%S%.3f"),
        packet.sender_ip,
        packet.sender_mac,
        packet.target_ip,
        packet.target_mac
    )
}

pub fn list_log_files(directory: &Path) -> Result<Vec<PathBuf>, String> {
    if !directory.exists() {
        return Ok(Vec::new());
    }
    let mut files = fs::read_dir(directory)
        .map_err(|error| error.to_string())?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("log-") && name.ends_with(".txt"))
        })
        .collect::<Vec<_>>();
    files.sort_by_key(|path| fs::metadata(path).and_then(|meta| meta.modified()).ok());
    files.reverse();
    Ok(files)
}

pub fn load_log_entries(path: &Path) -> Result<Vec<ArpLogEntry>, String> {
    let file = File::open(path).map_err(|error| error.to_string())?;
    let mut entries = Vec::new();
    for line in BufReader::new(file).lines() {
        let line = line.map_err(|error| error.to_string())?;
        if line.len() < 25 {
            continue;
        }
        let Ok(timestamp) = NaiveDateTime::parse_from_str(&line[..23], "%Y-%m-%d %H:%M:%S%.3f") else {
            continue;
        };
        let timestamp: DateTime<Local> = Local
            .from_local_datetime(&timestamp)
            .single()
            .unwrap_or_else(Local::now);
        let remainder = &line[24..];
        let (operation, details) = remainder
            .split_once(' ')
            .unwrap_or((remainder, ""));
        let event_type = match operation {
            "REQ" => "ARP request",
            "RSP" => "ARP response",
            _ => "ARP packet",
        };
        entries.push(ArpLogEntry {
            timestamp,
            event_type: event_type.to_owned(),
            details: details.to_owned(),
            raw_line: line,
        });
    }
    Ok(entries)
}
