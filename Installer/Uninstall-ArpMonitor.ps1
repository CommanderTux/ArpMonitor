# Uninstall-ArpMonitor.ps1 - PowerShell script to uninstall ArpMonitor

# Check if running as Administrator
$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
if (-not $isAdmin) {
    Write-Host "This script must be run as Administrator!" -ForegroundColor Red
    Write-Host "Please right-click this script and select 'Run as administrator'" -ForegroundColor Red
    Pause
    exit 1
}

Write-Host "Uninstalling ArpMonitor..." -ForegroundColor Yellow

try {
    # Get the directory where this script is located
    $scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
    $installPath = "$env:ProgramFiles\ArpMonitor"

    # Remove desktop shortcut
    $desktopPath = "$env:USERPROFILE\Desktop"
    $shortcutPath = Join-Path $desktopPath "ArpMonitor.lnk"

    if (Test-Path $shortcutPath) {
        Remove-Item $shortcutPath -Force
        Write-Host "Removed desktop shortcut" -ForegroundColor Yellow
    }

    # Remove application directory
    if (Test-Path $installPath) {
        Remove-Item $installPath -Recurse -Force
        Write-Host "Removed application directory: $installPath" -ForegroundColor Yellow
    }

    Write-Host "ArpMonitor uninstalled successfully!" -ForegroundColor Green

} catch {
    Write-Host "Uninstallation failed with error: $($_.Exception.Message)" -ForegroundColor Red
    Pause
    exit 1
}

Pause