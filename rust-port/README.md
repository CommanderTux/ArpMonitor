# ArpMonitor Rust port

This folder contains a Rust desktop rebuild of ArpMonitor. It keeps the C# / WPF application in the parent folder so the two versions can be compared while the port is being brought up.

The Rust version includes adapter selection, ARP capture, event filtering and search, the live IP-to-MAC table, daily rotating logs, log browsing, snapshot export, and the original capture and alert options. It reads and writes the same per-user settings file at `%LOCALAPPDATA%\ArpMonitor\appsettings.json`.

## Build on Windows

Install the stable Rust 1.95+ toolchain with `rustup`, plus the Visual Studio C++ Build Tools workload and a Windows SDK. For linking, also install the [Npcap SDK](https://npcap.com/guide/npcap-devguide.html) (the Npcap runtime driver alone does not include its import library). Set `NPCAP_SDK_DIR` to the extracted SDK folder. The parent PowerShell build script initializes the Visual Studio C++ environment and builds the release executable:

```powershell
$env:NPCAP_SDK_DIR = 'C:\path\to\npcap-sdk'
..\BuildRust.ps1
```

The executable is `target\release\ArpMonitor.exe`; the build script also copies the default settings and license notices there. The Windows icon comes from the repository's `app.ico` and is embedded in the executable and installer shortcuts. To build the Program Files installer after building the executable, run `..\BuildRustInstaller.ps1`; the installer is created at `dist\ArpMonitor-Setup-1.0.1.exe` and uses Inno Setup 7 (the script also accepts Inno Setup 6). The first build needs internet access so Cargo can download the Rust crates. If building directly with Cargo, set `LIBPCAP_LIBDIR` to the SDK library folder for the target architecture as well (for example, `Join-Path $env:NPCAP_SDK_DIR 'Lib\x64'`).

Live capture requires Npcap. Install Npcap with its packet capture driver and run ArpMonitor with the permissions required by that Npcap installation. The Rust executable does not bundle Npcap.

You can also build from the parent project folder with `BuildRust.ps1`.

## Dependencies and license

The application source is licensed under GPL-3.0-only, like the C# project. The desktop UI uses eframe/egui; live adapter capture uses pcap; native file dialogs use rfd; clipboard support uses arboard. See [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) for package licenses. The application license is in the parent folder's [LICENSE](../LICENSE).
