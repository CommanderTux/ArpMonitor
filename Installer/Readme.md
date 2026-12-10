# ArpMonitor installer

The supported installer is the package created in `Installer\Package`.

From the project root, run `BuildAndInstall.ps1`. It builds the Release version and prepares the package. To install, double-click `Installer\Package\Install-ArpMonitor.bat` and approve the Windows administrator prompt. The app is copied to `%ProgramFiles%\ArpMonitor`, and a desktop shortcut is created.

To remove it, double-click `Installer\Package\Uninstall-ArpMonitor.bat` and approve the administrator prompt. The app folder and desktop shortcut are removed. User settings and logs in `%LOCALAPPDATA%\ArpMonitor` are preserved.

The package includes the app and its NuGet dependencies. It does not bundle or install the .NET 8 Desktop Runtime or packet capture driver; those must already be installed on the target PC. Build output is staged under `Installer\Output\Application`, so a running copy in `bin\Release` does not block packaging.
