# ArpMonitor

ArpMonitor is a Windows application for monitoring ARP (Address Resolution Protocol) activity on your network.

## Views and features

- **Events** shows new stations, address changes, repeated activity, and MAC addresses claiming multiple IP addresses. Filter and search events, inspect IP details, and copy selected records.
- **ARP Log** browses the daily capture logs and searches their packet entries.
- **IP - MAC** shows the current IP-to-MAC table, including last update and packet count. Filter to MAC addresses associated with multiple IP addresses, then save a snapshot.
- **Options** configures the capture adapter, promiscuous capture, link-local handling, host retention, log folder and per-file size, and event notifications.

Settings are stored per user under `%LOCALAPPDATA%\ArpMonitor\appsettings.json`. Log files are written to `%LOCALAPPDATA%\ArpMonitor` by default and roll over into numbered daily files when they reach the configured size.

## Third-party assets

The navigation symbols are drawn directly as WPF vector geometry; the project does not bundle third-party icon files. Third-party package notices are listed in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

## License

The ArpMonitor application source code is licensed under **GNU GPL-3.0-only**. See [LICENSE](LICENSE) for the license identifier and the full license text online. Third-party packages and icon assets retain their own licenses; see [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

## Building the Application

To build and create an installer for ArpMonitor, follow these steps:

1. Open PowerShell in the ArpMonitor directory.
2. Run:
   ```powershell
   .\BuildAndInstall.ps1
   ```

This builds the application in Release mode and creates a package in `Installer/Package`.

## Installer Package Contents

The installer package contains:
- `ArpMonitor.exe` - The main application executable
- `ArpMonitor.dll` - Application library
- `appsettings.json` - Configuration file
- `app.ico` - Application icon
- `Install-ArpMonitor.bat` - Installer; double-click it and accept the Windows administrator prompt
- `Uninstall-ArpMonitor.bat` - Uninstaller; double-click it and accept the Windows administrator prompt
- All required dependency DLLs

## Installation

1. Navigate to `Installer/Package`.
2. Double-click `Install-ArpMonitor.bat` and accept the Windows administrator prompt.
3. The application is installed in `%ProgramFiles%\ArpMonitor`, with a desktop shortcut.

## Uninstallation

1. Navigate to `Installer/Package`.
2. Double-click `Uninstall-ArpMonitor.bat` and accept the Windows administrator prompt.
3. The application folder and desktop shortcut are removed.

## Prerequisites

- .NET 8.0 Desktop Runtime (the package is framework-dependent and does not install .NET)
- Windows with WPF support
- Administrator approval when prompted by the installer

## Dependencies

The application uses:
- SharpPcap 6.3.1 (for packet capture)
- PacketDotNet (for network packet analysis)
