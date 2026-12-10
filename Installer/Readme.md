# ArpMonitor Installer

This installer package will install the ArpMonitor application on Windows systems.

## Features
- Installs the main application executable
- Includes all required dependencies
- Creates desktop shortcut
- Registers application in Windows Start Menu
- Configures proper permissions for network access

## Installation Requirements
- Windows 10 or later (or Windows 11)
- .NET 8.0 Runtime (will be included in installer)

## Optimization Notes

### Security Considerations:
1. The application requires administrator privileges to capture network packets
2. This is necessary because it uses SharpPcap which interfaces directly with the network driver
3. The installer will prompt for administrator rights during installation

### Performance Optimizations:
1. **Time Window Management**: 
   - Default 30-minute window for ARP entries
   - Automatic cleanup of expired entries
   - Efficient data structures to minimize memory usage

2. **Network Capture Efficiency**:
   - Uses BPF (Berkeley Packet Filter) kernel-side filtering to capture only ARP packets
   - Promiscuous mode enabled on Ethernet interfaces only
   - 1000ms read timeout for responsive stop operations

3. **UI Responsiveness**:
   - Threading considerations for UI updates
   - Efficient data binding to ObservableCollection
   - Periodic cleanup timer (every 10% of window time)

### Installation Process:
1. The installer will check for .NET 8.0 runtime
2. Creates installation directory
3. Copies all necessary files
4. Sets up desktop shortcut and Start Menu entry
5. Ensures proper permissions

## Dependencies Included:
- ArpMonitor.exe (main application)
- ArpMonitor.dll 
- SharpPcap.dll
- PacketDotNet.dll
- System.Text.Encoding.CodePages.dll
- .NET 8.0 Runtime (if not present)

## Build Instructions

### Prerequisites
1. WiX Toolset installed (https://wixtoolset.org/)
2. Visual Studio or dotnet CLI for building the application
3. Administrator privileges for building installer

### Build Process
```powershell
# Navigate to the Installer directory
cd Installer

# Run the build script
.\BuildInstaller.ps1
```

This will:
1. Build the ArpMonitor application in Release mode
2. Compile the WiX source file
3. Create an MSI installer in the Output directory