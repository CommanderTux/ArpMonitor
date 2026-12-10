# CreateInstaller.ps1 - Simple installer creation script for ArpMonitor

param(
    [string]$OutputDirectory = "..\Installer\Package"
)

Write-Host "Creating ArpMonitor installer package..." -ForegroundColor Green

# Create output directory if it doesn't exist
if (!(Test-Path $OutputDirectory)) {
    New-Item -ItemType Directory -Path $OutputDirectory -Force
}

# Get the current directory (where this script is located)
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path

# Define source directories
$sourceDir = "..\bin\Release\net8.0-windows"
$destDir = $OutputDirectory

# Copy all application files
Write-Host "Copying application files..." -ForegroundColor Yellow
Copy-Item "$sourceDir\*" $destDir -Recurse -Force

# Create a simple installer batch file that can be used to install the application
$installScriptContent = @'
@echo off
echo Installing ArpMonitor...
echo.

REM Create installation directory
if not exist "%ProgramFiles%\ArpMonitor" (
    mkdir "%ProgramFiles%\ArpMonitor"
)

REM Copy files
xcopy /E /I /Y "%~dp0*" "%ProgramFiles%\ArpMonitor\"

REM Create desktop shortcut (optional)
set "desktop=%USERPROFILE%\Desktop"
if exist "%desktop%\ArpMonitor.lnk" (
    del "%desktop%\ArpMonitor.lnk"
)

REM Create shortcut on desktop
echo Set oWS = WScript.CreateObject("WScript.Shell") > "%temp%\create_shortcut.vbs"
echo sLinkFile = "%desktop%\ArpMonitor.lnk" >> "%temp%\create_shortcut.vbs"
echo Set oLink = oWS.CreateShortcut(sLinkFile) >> "%temp%\create_shortcut.vbs"
echo oLink.TargetPath = "%ProgramFiles%\ArpMonitor\ArpMonitor.exe" >> "%temp%\create_shortcut.vbs"
echo oLink.WorkingDirectory = "%ProgramFiles%\ArpMonitor" >> "%temp%\create_shortcut.vbs"
echo oLink.Save >> "%temp%\create_shortcut.vbs"
cscript //nologo "%temp%\create_shortcut.vbs"
del "%temp%\create_shortcut.vbs"

echo.
echo ArpMonitor installed successfully!
echo Press any key to exit...
pause
'@

# Create the installation script
$installScriptPath = Join-Path $OutputDirectory "Install-ArpMonitor.bat"
Set-Content -Path $installScriptPath -Value $installScriptContent

# Create uninstall script
$uninstallScriptContent = @'
@echo off
echo Uninstalling ArpMonitor...
echo.

REM Remove desktop shortcut
set "desktop=%USERPROFILE%\Desktop"
if exist "%desktop%\ArpMonitor.lnk" (
    del "%desktop%\ArpMonitor.lnk"
)

REM Remove application directory
if exist "%ProgramFiles%\ArpMonitor" (
    rmdir /S /Q "%ProgramFiles%\ArpMonitor"
)

echo.
echo ArpMonitor uninstalled successfully!
echo Press any key to exit...
pause
'@

# Create the uninstallation script
$uninstallScriptPath = Join-Path $OutputDirectory "Uninstall-ArpMonitor.bat"
Set-Content -Path $uninstallScriptPath -Value $uninstallScriptContent

Write-Host "Installer package created in: $OutputDirectory" -ForegroundColor Green
Write-Host "Files included:" -ForegroundColor Yellow
Get-ChildItem $OutputDirectory | ForEach-Object { Write-Host "  $($_.Name)" }

Write-Host "Installation instructions:" -ForegroundColor Cyan
Write-Host "1. Run Install-ArpMonitor.bat as Administrator"
Write-Host "2. Run Uninstall-ArpMonitor.bat to remove the application"