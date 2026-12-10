# CompleteSetup.ps1 - Complete setup and installation script for ArpMonitor

param(
    [switch]$BuildOnly,
    [switch]$InstallOnly
)

Write-Host "=========================================" -ForegroundColor Green
Write-Host "ArpMonitor Complete Setup Script" -ForegroundColor Green
Write-Host "=========================================" -ForegroundColor Green

# Check if running as Administrator (for installation)
$isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)

try {
    # Build the application if not using install-only mode
    if (-not $InstallOnly) {
        Write-Host "Building ArpMonitor application..." -ForegroundColor Yellow

        # Restore packages first
        Write-Host "Restoring NuGet packages..." -ForegroundColor Yellow
        dotnet restore

        if ($LASTEXITCODE -ne 0) {
            throw "Failed to restore NuGet packages"
        }

        # Build the application
        Write-Host "Building application in Release mode..." -ForegroundColor Yellow
        dotnet build -c Release

        if ($LASTEXITCODE -ne 0) {
            throw "Build failed"
        }

        Write-Host "Build completed successfully!" -ForegroundColor Green
    }

    # Create installer package
    if (-not $BuildOnly) {
        Write-Host "Creating installer package..." -ForegroundColor Yellow

        Set-Location .\Installer

        # Check if we have the necessary files
        $packageDir = "..\Installer\Package"
        if (!(Test-Path $packageDir)) {
            New-Item -ItemType Directory -Path $packageDir -Force
        }

        # Copy application files from bin directory
        $binDir = "..\bin\Release\net8.0-windows"
        if (Test-Path $binDir) {
            Write-Host "Copying application files..." -ForegroundColor Yellow
            Copy-Item "$binDir\*" $packageDir -Recurse -Force
        } else {
            throw "Application binaries not found in $binDir"
        }

        # Copy installer scripts to package directory
        Copy-Item ".\Install-ArpMonitor.ps1" $packageDir -Force
        Copy-Item ".\Uninstall-ArpMonitor.ps1" $packageDir -Force

        Write-Host "Installer package created successfully!" -ForegroundColor Green
        Write-Host ""
        Write-Host "Package location: $packageDir" -ForegroundColor Cyan
    }

    if (-not $InstallOnly) {
        Write-Host "Build and packaging completed successfully!" -ForegroundColor Green
        Write-Host ""
        Write-Host "To install ArpMonitor:" -ForegroundColor Cyan
        Write-Host "1. Navigate to the Package directory" -ForegroundColor White
        Write-Host "2. Run Install-ArpMonitor.ps1 as Administrator" -ForegroundColor White
    } else {
        Write-Host "Installation files created in Package directory!" -ForegroundColor Green
    }

    Write-Host ""
    Write-Host "=========================================" -ForegroundColor Green

} catch {
    Write-Host "Error occurred: $($_.Exception.Message)" -ForegroundColor Red
    Write-Host "Stack Trace: $($_.Exception.StackTrace)" -ForegroundColor Red
    Pause
    exit 1
}

Pause