use std::fs;
use std::path::Path;

use chrono::Local;

use crate::model::ArpRow;

pub fn write_snapshot(path: &Path, rows: &[ArpRow], alert_count: u64) -> Result<(), String> {
    let mut rows = rows.to_vec();
    rows.sort_by(|left, right| left.ip_address.cmp(&right.ip_address));

    let mut output = String::new();
    output.push_str(&format!(
        "ARP Monitor snapshot — {}\n",
        Local::now().format("%Y-%m-%d %H:%M:%S")
    ));
    output.push_str(&format!("Hosts: {}   Alerts: {alert_count}\n\n", rows.len()));
    output.push_str(&format!(
        "{:15} {:18} {:16} {:16} {:>6}  {:13} {}\n",
        "IP Address", "MAC", "First Seen", "Last Seen", "Count", "Alert", "Detail"
    ));
    output.push_str(&format!("{}\n", "-".repeat(100)));
    for row in rows {
        output.push_str(&format!(
            "{:15} {:18} {:16} {:16} {:>6}  {:13} {}\n",
            row.ip_address,
            row.mac_address,
            row.first_seen.format("%H:%M:%S"),
            row.last_seen.format("%H:%M:%S"),
            row.packet_count,
            if row.alert.is_empty() { "-" } else { &row.alert },
            row.alert_detail
        ));
    }
    fs::write(path, output.replace('\n', "\r\n")).map_err(|error| error.to_string())
}
