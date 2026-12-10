# BuildAndInstall.ps1 - Complete build and install script for ArpMonitor

Write-Host "Building and packaging ArpMonitor..." -ForegroundColor Green

try {
    # Build the application
    Write-Host "Building ArpMonitor application..." -ForegroundColor Yellow
    dotnet build -c Release

    if ($LASTEXITCODE -ne 0) {
        throw "Build failed"
    }

    # Create installer package
    Write-Host "Creating installer package..." -ForegroundColor Yellow
    Set-Location .\Installer
    .\CreateInstaller.ps1

    if ($LASTEXITCODE -ne 0) {
        throw "Installer creation failed"
    }

    Write-Host "Build and packaging completed successfully!" -ForegroundColor Green
    Write-Host ""
    Write-Host "The installer package is located in:" -ForegroundColor Cyan
    Write-Host "..\Installer\Package" -ForegroundColor White
    Write-Host ""
    Write-Host "To install ArpMonitor:" -ForegroundColor Cyan
    Write-Host "1. Navigate to ..\Installer\Package" -ForegroundColor White
    Write-Host "2. Run Install-ArpMonitor.bat as Administrator" -ForegroundColor White
    Write-Host "3. The application will be installed in Program Files\ArpMonitor" -ForegroundColor White

} catch {
    Write-Host "Error occurred: $($_.Exception.Message)" -ForegroundColor Red
    exit 1
}