# ArpMonitor

ArpMonitor monitors ARP activity on Windows and tracks IP-to-MAC mappings. The current desktop rebuild is written in Rust; the earlier C# / WPF implementation remains in the repository for reference.

## Install

Download `ArpMonitor-Setup-1.0.1.exe` from the [latest GitHub release](https://github.com/CommanderTux/ArpMonitor/releases/latest) and run it. The installer requests administrator approval and defaults to `%ProgramFiles%\ArpMonitor`. It creates a Start Menu shortcut and offers an optional desktop shortcut.

ArpMonitor requires Npcap for live packet capture. Npcap is a separate prerequisite and is not bundled with this installer. Install Npcap with its packet capture driver before starting a capture.

Settings and logs are stored under `%LOCALAPPDATA%\ArpMonitor` by default.

## Build from source

Install the stable Rust toolchain, Visual Studio C++ Build Tools, a Windows SDK, and the Npcap SDK. Set `NPCAP_SDK_DIR` to the extracted Npcap SDK directory, then build the application and installer from PowerShell:

```powershell
.\BuildRust.ps1
.\BuildRustInstaller.ps1
```

The executable is written to `rust-port\target\release\ArpMonitor.exe`; the installer is written to `rust-port\dist\ArpMonitor-Setup-1.0.1.exe`. Building the installer requires Inno Setup 7 (the script also accepts Inno Setup 6).

See [rust-port/README.md](rust-port/README.md) for Rust project details and [THIRD-PARTY-NOTICES.md](rust-port/THIRD-PARTY-NOTICES.md) for dependency licenses.

## License

ArpMonitor is licensed under GPL-3.0-only. See [LICENSE](LICENSE).
