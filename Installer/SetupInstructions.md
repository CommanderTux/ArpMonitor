# ArpMonitor Setup and Installation Guide

## Overview

This guide provides complete instructions for installing, configuring, and using the ArpMonitor application. ArpMonitor is a Windows application that monitors ARP (Address Resolution Protocol) packets on network interfaces.

## System Requirements

### Minimum Requirements
- Windows 10 or later (Windows 11 recommended)
- Administrator privileges for installation and execution
- .NET 8.0 Runtime
- At least 50MB available disk space

### Recommended Requirements
- Windows 10/11 Pro or Enterprise
- 4GB RAM minimum
- Modern processor with multiple cores
- Active network interface for monitoring

## Installation Methods

### Method 1: Using MSI Installer (Recommended)

1. **Download the Installer**
   - Obtain the latest `ArpMonitor.msi` file from the official source

2. **Run as Administrator**
   - Right-click on the `.msi` file
   - Select "Run as administrator"

3. **Follow Installation Wizard**
   - Click "Next" to proceed through the installation steps
   - Review and accept the license agreement
   - Choose the installation directory (default: `C:\Program Files\ArpMonitor`)
   - Select components to install (all components are selected by default)
   - Click "Install" to begin installation

4. **Complete Installation**
   - Wait for the installation to complete
   - Click "Finish" to close the wizard
   - The application will be installed with desktop shortcut and Start Menu entry

### Method 2: Manual Installation (Command Line)

1. **Extract Files**
   - Extract all installer package files to a temporary directory

2. **Run Installation Script**
   ```powershell
   .\Install-ArpMonitor.ps1
   ```

3. **Administrator Privileges Required**
   - The script must be run with administrator privileges
   - Right-click PowerShell and select "Run as administrator"

### Method 3: Manual Installation (File Copy)

1. **Create Installation Directory**
   ```cmd
   mkdir "C:\Program Files\ArpMonitor"
   ```

2. **Copy Application Files**
   - Copy all application files to the installation directory:
     - `ArpMonitor.exe`
     - `ArpMonitor.dll`
     - `SharpPcap.dll`
     - `PacketDotNet.dll`
     - `System.Text.Encoding.CodePages.dll`
     - `appsettings.json`
     - `app.ico`

3. **Create Shortcuts**
   - Create desktop shortcut pointing to `ArpMonitor.exe`
   - Create Start Menu entry for easy access

## Configuration

### Main Configuration File

The application's behavior is controlled by the `appsettings.json` file in the installation directory:

```json
{
  "Window": "00:30:00",
  "UiRefresh": "00:00:10",
  "EnableAlerts": true,
  "AlertSound": true
}
```

### Configuration Options

| Setting | Default Value | Description |
|---------|---------------|-------------|
| **Window** | `00:30:00` | Time window for ARP entry expiration (30 minutes) |
| **UiRefresh** | `00:00:10` | UI refresh interval (10 seconds) |
| **EnableAlerts** | `true` | Enable or disable alerts |
| **AlertSound** | `true` | Enable or disable alert sounds |

### Modifying Configuration

1. Close the ArpMonitor application
2. Edit `appsettings.json` in the installation directory
3. Save changes
4. Restart the application for changes to take effect

## Running ArpMonitor

### Prerequisites

Before running ArpMonitor, ensure you have:
1. Administrator privileges (required for network access)
2. Active network interface(s) to monitor
3. .NET 8.0 runtime installed

### Starting the Application

#### From Desktop Shortcut
- Double-click the ArpMonitor desktop shortcut

#### From Start Menu
- Open Start Menu → All Apps → ArpMonitor → ArpMonitor

#### From Command Line
```cmd
"C:\Program Files\ArpMonitor\ArpMonitor.exe"
```

### Initial Setup

Upon first launch, the application will:
1. Initialize network interface detection
2. Begin monitoring ARP packets
3. Display current ARP table in real-time
4. Set up automatic cleanup of expired entries

## Uninstallation

### Using Windows Control Panel (Recommended)
1. Open "Control Panel"
2. Go to "Programs" → "Programs and Features"
3. Find "ArpMonitor" in the list
4. Select it and click "Uninstall"
5. Follow the uninstallation wizard prompts

### Using Uninstall Script
1. Run `Uninstall-ArpMonitor.ps1` as administrator:
   ```powershell
   .\Uninstall-ArpMonitor.ps1
   ```
2. The script will remove all application files and shortcuts

## Troubleshooting

### Common Issues and Solutions

#### Issue: "Access Denied" Error
**Cause**: Running without administrator privileges
**Solution**: Right-click the application or installer and select "Run as administrator"

#### Issue: Application Crashes on Startup
**Cause**: Missing .NET 8.0 runtime or corrupted installation
**Solution**:
1. Install .NET 8.0 runtime from Microsoft's website
2. Reinstall ArpMonitor using MSI installer

#### Issue: No Network Interfaces Detected
**Cause**: Network adapter issues or insufficient permissions
**Solution**:
1. Ensure network adapters are enabled
2. Run application as administrator
3. Check Windows Event Viewer for detailed error information

#### Issue: High CPU Usage
**Cause**: Network interface with high ARP traffic
**Solution**:
1. Adjust `UiRefresh` setting in `appsettings.json`
2. Increase the time window for ARP entries
3. Monitor system resources during operation

### Logging and Diagnostics

The application logs information to Windows Event Viewer under "Applications" log:
- Source: ArpMonitor
- Log level: Information, Warning, Error

## Security Considerations

### Network Monitoring Permissions

ArpMonitor requires administrator privileges because:
1. Direct access to network drivers via SharpPcap library
2. Activation of promiscuous mode on network interfaces
3. Interface configuration changes require administrator rights

### Data Privacy

- ArpMonitor only captures ARP packets (no data transmission)
- No external connections are established
- All data remains local to the system

## Support and Contact

For technical support or issues with the application:
1. Check installation logs in Windows Event Viewer
2. Review application error messages
3. Consult system event logs
4. Contact technical support if needed

## Version Information

### Current Version: 1.0.0
- Release date: June 2026
- Compatible with Windows 10 and later

## License

ArpMonitor is distributed under the MIT License. See LICENSE file for more information.