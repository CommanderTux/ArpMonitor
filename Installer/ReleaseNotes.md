# ArpMonitor Release Notes

## Version 1.0.0 (June 2026)

### Initial Release

This is the first official release of ArpMonitor, a Windows application designed to monitor ARP (Address Resolution Protocol) packets on network interfaces.

### Key Features

#### Core Functionality
- Real-time ARP packet capture from all network interfaces
- Automatic cleanup of expired ARP entries based on configurable time windows
- User-friendly interface showing current ARP table status
- Configurable refresh intervals for UI updates
- Support for multiple network interfaces

#### Technical Specifications
- Built with .NET 8.0 and C#
- Uses SharpPcap library for low-level packet capture
- Implements PacketDotNet for packet parsing
- Supports Windows 10 and later operating systems
- Requires administrator privileges for network access

### Installation

#### Prerequisites
- Windows 10 or later
- Administrator privileges for installation
- .NET 8.0 runtime (included in installer)

#### Installation Steps
1. Run the MSI installer as administrator
2. Follow the installation wizard prompts
3. Application will be installed to `C:\Program Files\ArpMonitor`
4. Desktop shortcut and Start Menu entry will be created

### Configuration

The application can be configured through the `appsettings.json` file:

```json
{
  "Window": "00:30:00",
  "UiRefresh": "00:00:10",
  "EnableAlerts": true,
  "AlertSound": true
}
```

### Known Issues

#### Current Limitations
1. **Administrator Privileges Required**: The application must be run with administrator privileges to access network interfaces
2. **Network Interface Detection**: May not detect all virtual network interfaces in some configurations
3. **Performance on High-Traffic Networks**: On networks with high ARP activity, UI updates may be slightly delayed

#### Workarounds
1. Always run as administrator to avoid permission issues
2. Adjust time window and refresh settings in appsettings.json for better performance
3. Monitor system resources during operation

### System Requirements

#### Minimum Requirements
- Windows 10 or later (Windows 11 recommended)
- Administrator privileges for installation and execution
- .NET 8.0 Runtime
- At least 50MB available disk space

#### Recommended Requirements
- Windows 10/11 Pro or Enterprise
- 4GB RAM minimum
- Modern processor with multiple cores
- Active network interface for monitoring

### Security Considerations

#### Network Monitoring Permissions
The application requires elevated privileges because:
1. Direct access to network drivers via SharpPcap library
2. Activation of promiscuous mode on network interfaces
3. Interface configuration changes require administrator rights

#### Data Privacy
- ArpMonitor only captures ARP packets (no data transmission)
- No external connections are established
- All data remains local to the system

### Support and Feedback

For support or issues with the application:
1. Check installation logs
2. Review application error messages
3. Consult system event logs
4. Contact technical support if needed

## Future Roadmap

### Planned Enhancements (Version 1.1+)

#### Alert System
- Configurable alerts for ARP changes
- Email notification capabilities
- Log file export functionality

#### Performance Improvements
- Enhanced multi-threading capabilities
- Database integration for persistent storage
- Improved UI responsiveness on high-traffic networks

#### Additional Features
- Network-wide monitoring capabilities
- Web-based dashboard interface
- Cloud integration for remote monitoring

### Development Status

This is the initial release of ArpMonitor. The application is stable and ready for production use, but ongoing development will focus on:
1. Enhancing alerting capabilities
2. Improving performance on high-traffic networks
3. Adding export and reporting features
4. Expanding monitoring capabilities

## Changelog

### v1.0.0 (June 2026)
- Initial release of ArpMonitor application
- Core ARP packet capture functionality
- Basic UI with real-time ARP table display
- Time-based expiration system for ARP entries
- Installer package with WiX toolset
- Documentation and setup instructions

## Contact Information

For technical support, feedback, or feature requests:
- Email: support@arpmonitor.com
- GitHub: https://github.com/arpmonitor/arpmonitor
- Documentation: https://arpmonitor.com/docs

## License

ArpMonitor is distributed under the MIT License. See LICENSE file for more information.