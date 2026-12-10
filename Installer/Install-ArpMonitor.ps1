# Install-ArpMonitor.ps1 - PowerShell script to install ArpMonitor

# Check if running as Administrator
$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Host "This script must be run as Administrator!" -ForegroundColor Red
    Write-Host "Please right-click this script and select 'Run as administrator'" -ForegroundColor Red
    Pause
    exit 1
}

Write-Host "Installing ArpMonitor..." -ForegroundColor Green

# Get the directory where this script is located
$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$appDir = Join-Path $scriptDir "ArpMonitor"

try {
    # Create installation directory
    $installPath = "$env:ProgramFiles\ArpMonitor"
    if (!(Test-Path $installPath)) {
        New-Item -ItemType Directory -Path $installPath -Force
        Write-Host "Created installation directory: $installPath" -ForegroundColor Yellow
    }

    # Copy all application files
    Write-Host "Copying application files..." -ForegroundColor Yellow
    Copy-Item "$scriptDir\*" $installPath -Recurse -Force

    # Create desktop shortcut
    $desktopPath = "$env:USERPROFILE\Desktop"
    $shortcutPath = Join-Path $desktopPath "ArpMonitor.lnk"

    if (Test-Path $shortcutPath) {
        Remove-Item $shortcutPath -Force
        Write-Host "Removed existing shortcut" -ForegroundColor Yellow
    }

    # Create new shortcut
    $shell = New-Object -ComObject WScript.Shell
    $shortcut = $shell.CreateShortcut($shortcutPath)
    $shortcut.TargetPath = "$installPath\ArpMonitor.exe"
    $shortcut.WorkingDirectory = $installPath
    $shortcut.Save()

    Write-Host "Created desktop shortcut: $shortcutPath" -ForegroundColor Yellow

    Write-Host "ArpMonitor installed successfully!" -ForegroundColor Green
    Write-Host ""
    Write-Host "Application location: $installPath" -ForegroundColor Cyan
    Write-Host "Desktop shortcut created: $shortcutPath" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "To run ArpMonitor, double-click the desktop shortcut or execute:" -ForegroundColor Yellow
    Write-Host "$installPath\ArpMonitor.exe" -ForegroundColor White

} catch {
    Write-Host "Installation failed with error: $($_.Exception.Message)" -ForegroundColor Red
    Pause
    exit 1
}

Pause