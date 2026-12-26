# Third-party notices

ArpMonitor's Rust port uses the following third-party crates. Their licenses remain applicable to those crates and are not replaced by the ArpMonitor GPL-3.0-only license.

- [eframe 0.38.1](https://crates.io/crates/eframe/0.38.1) and [egui](https://crates.io/crates/egui) — MIT OR Apache-2.0.
- [pcap](https://crates.io/crates/pcap) — MIT OR Apache-2.0.
- [rfd](https://crates.io/crates/rfd) — MIT OR Apache-2.0.
- [arboard](https://crates.io/crates/arboard) — MIT OR Apache-2.0.
- [chrono](https://crates.io/crates/chrono) — MIT OR Apache-2.0.
- [serde](https://crates.io/crates/serde) and [serde_json](https://crates.io/crates/serde_json) — MIT OR Apache-2.0.

Each crate's transitive dependencies retain their own licenses. Cargo metadata and crate sources identify the complete dependency tree after the first dependency resolution.

Npcap is an external system requirement for packet capture. It is not distributed with ArpMonitor; install and license it separately.
