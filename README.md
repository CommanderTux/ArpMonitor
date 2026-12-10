# ArpMonitor

ArpMonitor is a Windows application for monitoring ARP (Address Resolution Protocol) activity on your network.

## Views and features

- **Events** shows new stations, address changes, repeated activity, and MAC addresses claiming multiple IP addresses. Filter and search events, inspect IP details, and copy selected records.
- **ARP Log** browses the daily capture logs and searches their packet entries.
- **IP - MAC** shows the current IP-to-MAC table, including last update and packet count. Filter to MAC addresses associated with multiple IP addresses, then save a snapshot.
- **Options** configures the capture adapter, promiscuous capture, link-local handling, host retention, log folder and per-file size, and event notifications.

Settings are stored per user under `%LOCALAPPDATA%\ArpMonitor\appsettings.json`. Log files are written to `%LOCALAPPDATA%\ArpMonitor` by default and roll over into numbered daily files when they reach the configured size.

## Third-party assets

The navigation uses five UIcons from Flaticon. Attribution and individual source pages are listed in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

## Building the Application

To build and create an installer for ArpMonitor, follow these steps:

1. Open PowerShell in the ArpMonitor directory
2. Run the following command:
   ```powershell
   .\BuildAndInstall.ps1
   ```

This will:
- Build the application in Release mode
- Create an installer package in the `Installer/Package` directory

## Installer Package Contents

The installer package contains:
- `ArpMonitor.exe` - The main application executable
- `ArpMonitor.dll` - Application library
- `appsettings.json` - Configuration file
- `app.ico` - Application icon
- `Install-ArpMonitor.bat` - Installation script (run as Administrator)
- `Uninstall-ArpMonitor.bat` - Uninstallation script
- All required dependency DLLs

## Installation

1. Navigate to the `Installer/Package` directory
2. Run `Install-ArpMonitor.bat` as Administrator
3. The application will be installed in `Program Files\ArpMonitor`

## Uninstallation

1. Navigate to the `Installer/Package` directory
2. Run `Uninstall-ArpMonitor.bat` as Administrator
3. The application will be removed from Program Files

## Prerequisites

- .NET 8.0 Runtime
- Windows with WPF support
- Administrator privileges for installation

## Dependencies

The application uses:
- SharpPcap 6.3.1 (for packet capture)
- PacketDotNet (for network packet analysis)
