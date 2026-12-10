# ArpMonitor Application Documentation

## Overview

ArpMonitor is a Windows application designed to monitor ARP (Address Resolution Protocol) packets on network interfaces. It captures and displays real-time ARP table information, helping network administrators detect potential security issues, network changes, or monitoring requirements.

## Key Features

### Core Functionality
- Real-time ARP packet capture from all network interfaces
- Automatic cleanup of expired ARP entries based on configurable time windows
- User-friendly interface showing current ARP table status
- Configurable refresh intervals for UI updates
- Support for multiple network interfaces

### Technical Specifications
- Built with .NET 8.0 and C#
- Uses SharpPcap library for low-level packet capture
- Implements PacketDotNet for packet parsing
- Supports Windows 10 and later operating systems
- Requires administrator privileges for network access

## Architecture

### Data Flow
```
Network Interface → SharpPcap Capture → PacketDotNet Parsing → ARP Table Management → UI Display
```

### Key Components
1. **NetworkCaptureService**: Handles packet capture from network interfaces
2. **ArpTableManager**: Manages ARP entries with time-based expiration
3. **UI Controller**: Updates user interface with current ARP table data
4. **Configuration Manager**: Reads settings from appsettings.json

## Configuration

### Settings File (appsettings.json)
```json
{
  "Window": "00:30:00",
  "UiRefresh": "00:00:10",
  "EnableAlerts": true,
  "AlertSound": true
}
```

### Configuration Parameters
- **Window**: Time window for ARP entry tracking (default: 30 minutes)
- **UiRefresh**: UI refresh interval (default: 10 seconds)
- **EnableAlerts**: Enable/disable alert notifications
- **AlertSound**: Enable/disable alert sounds

## Performance Optimizations

### Memory Management
- Automatic cleanup of expired ARP entries
- Time-based expiration system prevents memory bloat
- Efficient data structures for fast lookups

### Network Efficiency
- BPF kernel-side filtering to capture only ARP packets
- 1000ms read timeout for responsive stop operations
- Interface selection to monitor only physical network adapters

### CPU Usage
- Background cleanup timer runs every 10% of window time
- Separated UI update thread from packet capture
- Efficient data binding using ObservableCollection

## Security Considerations

### Privilege Requirements
The application requires administrator privileges because:
1. Direct interface with network driver (SharpPcap)
2. Activation of promiscuous mode on network interfaces
3. Interface configuration changes require elevated permissions

### Network Access
- Only captures ARP packets (no data transmission)
- No external network connections established
- Local monitoring only, no remote access capabilities

## Installation Process

### Prerequisites
- Windows 10 or later
- Administrator privileges for installation
- .NET 8.0 runtime (included in installer)

### Installation Steps
1. Run the MSI installer as administrator
2. Follow the installation wizard prompts
3. Application will be installed to `C:\Program Files\ArpMonitor`
4. Desktop shortcut and Start Menu entry will be created

## Usage Instructions

### Starting the Application
1. Launch ArpMonitor.exe from desktop shortcut or Start Menu
2. The application will prompt for administrator privileges
3. Main window displays current ARP table status

### Monitoring Features
- Real-time ARP packet capture
- Automatic cleanup of expired entries
- Configurable time windows
- UI refresh control

## Troubleshooting

### Common Issues and Solutions
1. **"Access Denied" Errors**
   - Run application as administrator
   - Check Windows Defender Firewall settings
   - Verify network adapter permissions

2. **No ARP Packets Detected**
   - Ensure proper network interface configuration
   - Check that promiscuous mode is enabled
   - Verify network adapter status

3. **Performance Issues**
   - Adjust window time in appsettings.json
   - Reduce UI refresh rate to minimize CPU usage
   - Monitor for system resource constraints

## Technical Details

### Dependencies
- .NET 8.0 Runtime
- SharpPcap library (for packet capture)
- PacketDotNet library (for packet parsing)
- System.Text.Encoding.CodePages.dll

### Network Interface Handling
- Automatically detects and monitors all physical network interfaces
- Excludes loopback and virtual interfaces
- Handles interface changes gracefully
- Supports multiple simultaneous interfaces

### Data Management
- Time-based expiration system for ARP entries
- Automatic cleanup of expired entries
- Efficient storage and retrieval mechanisms
- Thread-safe operations for concurrent access

## Future Enhancements (Planned)

### Planned Features
1. **Alert System**: Configurable alerts for ARP changes
2. **Logging**: Detailed logs to file for audit purposes
3. **Export Capabilities**: Export ARP table data in various formats
4. **Remote Monitoring**: Network-wide monitoring capabilities

### Performance Improvements
1. **Multi-threading**: Enhanced parallel processing
2. **Database Integration**: Persistent storage of ARP entries
3. **Web Interface**: Browser-based monitoring dashboard
4. **Cloud Integration**: Remote monitoring and reporting

## Support Information

For support or issues with the application, please:
1. Check installation logs
2. Review application error messages
3. Consult system event logs
4. Contact technical support if needed

## Compliance

This application is designed to comply with network monitoring best practices and follows security guidelines for network packet capture on Windows systems.

## Version History

### v1.0.0 (Initial Release)
- Core ARP monitoring functionality
- Basic UI interface
- Time-based expiration system
- Installer package with WiX

### Future Versions
- Enhanced alerting capabilities
- Export functionality
- Improved performance optimizations