use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use chrono::{Local, TimeZone};
use pcap::{Capture, Device, Error as PcapError};

use crate::model::{ArpPacketEvent, DeviceChoice};

#[derive(Debug)]
pub enum CaptureMessage {
    Packet(ArpPacketEvent),
    Error(String),
    Stopped,
}

pub struct CaptureWorker {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl CaptureWorker {
    pub fn start(device: DeviceChoice, promiscuous: bool, tx: Sender<CaptureMessage>) -> Result<Self, String> {
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);
        let thread = thread::Builder::new()
            .name("arp-monitor-capture".to_owned())
            .spawn(move || capture_loop(device, promiscuous, thread_stop, tx))
            .map_err(|error| error.to_string())?;
        Ok(Self {
            stop,
            thread: Some(thread),
        })
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for CaptureWorker {
    fn drop(&mut self) {
        self.stop();
    }
}

pub fn enumerate_ethernet_interfaces() -> Result<Vec<DeviceChoice>, String> {
    let devices = Device::list().map_err(|error| error.to_string())?;
    Ok(devices
        .into_iter()
        .filter_map(|device| {
            let desc = device.desc.unwrap_or_default();
            let name = device.name;
            let combined = format!("{name} {desc}").to_lowercase();
            if ["loopback", "lo ", "wi-fi", "wireless", "802.11", "wlan"]
                .iter()
                .any(|needle| combined.contains(needle))
            {
                return None;
            }
            let display_name = if desc.is_empty() {
                name.clone()
            } else {
                format!("{desc} ({name})")
            };
            Some(DeviceChoice { name, display_name })
        })
        .collect())
}

fn capture_loop(
    selected: DeviceChoice,
    promiscuous: bool,
    stop: Arc<AtomicBool>,
    tx: Sender<CaptureMessage>,
) {
    let result = (|| -> Result<(), String> {
        let device = Device::list()
            .map_err(|error| error.to_string())?
            .into_iter()
            .find(|device| device.name == selected.name)
            .ok_or_else(|| "The selected network adapter is no longer available.".to_owned())?;

        let mut capture = Capture::from_device(device)
            .map_err(|error| error.to_string())?
            .promisc(promiscuous)
            .timeout(1000)
            .open()
            .map_err(|error| error.to_string())?;
        capture
            .filter("arp", true)
            .map_err(|error| error.to_string())?;

        while !stop.load(Ordering::Relaxed) {
            match capture.next_packet() {
                Ok(packet) => {
                    if let Some(event) = parse_arp_frame(
                        packet.data,
                        packet.header.ts.tv_sec as i64,
                        packet.header.ts.tv_usec as u32,
                    ) {
                        if tx.send(CaptureMessage::Packet(event)).is_err() {
                            break;
                        }
                    }
                }
                Err(PcapError::TimeoutExpired) => continue,
                Err(error) => return Err(error.to_string()),
            }
        }
        Ok(())
    })();

    if let Err(error) = result {
        let _ = tx.send(CaptureMessage::Error(error));
    }
    let _ = tx.send(CaptureMessage::Stopped);
}

fn parse_arp_frame(frame: &[u8], seconds: i64, micros: u32) -> Option<ArpPacketEvent> {
    if frame.len() < 14 {
        return None;
    }
    let mut ethertype = u16::from_be_bytes([frame[12], frame[13]]);
    let mut arp_offset = 14;
    if ethertype == 0x8100 || ethertype == 0x88a8 || ethertype == 0x9100 {
        if frame.len() < 18 {
            return None;
        }
        ethertype = u16::from_be_bytes([frame[16], frame[17]]);
        arp_offset = 18;
    }
    if ethertype != 0x0806 || frame.len() < arp_offset + 28 {
        return None;
    }

    let arp = &frame[arp_offset..];
    let hardware_type = u16::from_be_bytes([arp[0], arp[1]]);
    let protocol_type = u16::from_be_bytes([arp[2], arp[3]]);
    if hardware_type != 1 || protocol_type != 0x0800 || arp[4] != 6 || arp[5] != 4 {
        return None;
    }
    let operation = match u16::from_be_bytes([arp[6], arp[7]]) {
        1 => "Request",
        2 => "Response",
        _ => return None,
    };
    let sender_mac = format_mac(&arp[8..14]);
    let sender_ip = format!("{}.{}.{}.{}", arp[14], arp[15], arp[16], arp[17]);
    let target_mac = format_mac(&arp[18..24]);
    let target_ip = format!("{}.{}.{}.{}", arp[24], arp[25], arp[26], arp[27]);
    let timestamp = Local
        .timestamp_opt(seconds, micros as u32 * 1000)
        .single()
        .unwrap_or_else(Local::now);

    Some(ArpPacketEvent {
        timestamp,
        operation: operation.to_owned(),
        sender_ip,
        sender_mac,
        target_ip,
        target_mac,
    })
}

fn format_mac(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(":")
}
