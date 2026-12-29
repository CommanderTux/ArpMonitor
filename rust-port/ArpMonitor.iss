#define AppName "ArpMonitor"
#define AppVersion "1.0.1"

[Setup]
AppId={{bd154986-6638-4ed3-bae6-cd4381a57151}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} 1.0
AppPublisher=ArpMonitor
SetupIconFile=..\app.ico
DefaultDirName={autopf}\ArpMonitor
DefaultGroupName=ArpMonitor
DisableProgramGroupPage=yes
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayName=ArpMonitor
UninstallDisplayIcon={app}\ArpMonitor.exe
LicenseFile=..\LICENSE
OutputDir=dist
OutputBaseFilename=ArpMonitor-Setup-{#AppVersion}
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
SetupLogging=yes

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional shortcuts:"; Flags: unchecked

[Files]
Source: "target\release\ArpMonitor.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "appsettings.json"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "THIRD-PARTY-NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\ArpMonitor"; Filename: "{app}\ArpMonitor.exe"; WorkingDir: "{app}"; IconFilename: "{app}\ArpMonitor.exe"
Name: "{autodesktop}\ArpMonitor"; Filename: "{app}\ArpMonitor.exe"; WorkingDir: "{app}"; IconFilename: "{app}\ArpMonitor.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\ArpMonitor.exe"; Description: "Launch ArpMonitor"; Flags: postinstall nowait skipifsilent
