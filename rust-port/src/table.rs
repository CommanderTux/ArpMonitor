use std::collections::HashMap;

use chrono::{DateTime, Duration, Utc};

use crate::model::{AppSettings, ArpPacketEvent, ArpRow};

pub fn ingest(
    rows: &mut HashMap<String, ArpRow>,
    packet: &ArpPacketEvent,
    settings: &AppSettings,
) -> Option<String> {
    if packet.sender_ip == "?" || packet.sender_mac == "?" || !usable_sender_ip(&packet.sender_ip, settings.include_link_local) {
        return None;
    }

    if !rows.contains_key(&packet.sender_ip) {
        rows.insert(
            packet.sender_ip.clone(),
            ArpRow {
                ip_address: packet.sender_ip.clone(),
                mac_address: packet.sender_mac.clone(),
                first_seen: packet.timestamp.clone(),
                last_seen: packet.timestamp.clone(),
                last_seen_utc: Utc::now(),
                packet_count: 1,
                alert: "New".to_owned(),
                alert_detail: String::new(),
            },
        );
        mark_mac_conflicts(rows, &packet.sender_ip, &packet.sender_mac);
        return Some("New".to_owned());
    }

    let old_mac = rows
        .get(&packet.sender_ip)
        .filter(|row| !row.mac_address.eq_ignore_ascii_case(&packet.sender_mac))
        .map(|row| row.mac_address.clone());

    if let Some(old_mac) = old_mac {
        if let Some(row) = rows.get_mut(&packet.sender_ip) {
            row.packet_count += 1;
            row.last_seen = packet.timestamp.clone();
            row.last_seen_utc = Utc::now();
            row.mac_address = packet.sender_mac.clone();
            row.alert = "MAC changed".to_owned();
            row.alert_detail = format!("old: {old_mac}");
        }
        mark_mac_conflicts(rows, &packet.sender_ip, &packet.sender_mac);
        return Some(format!("MAC changed: old: {old_mac}"));
    }

    if rows.get(&packet.sender_ip).is_some_and(ArpRow::has_alert) {
        mark_mac_conflicts(rows, &packet.sender_ip, &packet.sender_mac);
    }
    None
}

fn mark_mac_conflicts(rows: &mut HashMap<String, ArpRow>, ip: &str, mac: &str) {
    for (other_ip, row) in rows.iter_mut() {
        if other_ip != ip && row.mac_address.eq_ignore_ascii_case(mac) && row.alert != "IP conflict" {
            row.alert = "IP conflict".to_owned();
            row.alert_detail = format!("also claimed by {ip}");
        }
    }
}

fn usable_sender_ip(ip: &str, include_link_local: bool) -> bool {
    let Ok(address) = ip.parse::<std::net::Ipv4Addr>() else {
        return false;
    };
    if address.is_unspecified() || address.is_loopback() || address.is_multicast() || address.is_broadcast() {
        return false;
    }
    let octets = address.octets();
    if octets[0] == 0 || (!include_link_local && octets[0] == 169 && octets[1] == 254) {
        return false;
    }
    true
}

pub fn evict_stale(rows: &mut HashMap<String, ArpRow>, window_minutes: i64) -> usize {
    let cutoff: DateTime<Utc> = Utc::now() - Duration::minutes(window_minutes.clamp(1, 10080));
    let before = rows.len();
    rows.retain(|_, row| row.last_seen_utc >= cutoff);
    before - rows.len()
}
