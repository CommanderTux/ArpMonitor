# BuildInstaller.ps1
# PowerShell script to build the ArpMonitor MSI installer

param(
    [string]$SolutionDir = "..",
    [string]$OutputDir = "Output"
)

Write-Host "Building ArpMonitor Installer..." -ForegroundColor Green

try {
    # Check if running as administrator
    $currentUser = [System.Security.Principal.WindowsIdentity]::GetCurrent()
    $principal = New-Object System.Security.Principal.WindowsPrincipal($currentUser)

    try {
        $adminRole = [System.Security.Principal.WindowsBuiltInRoles]::Administrator
        $isAdmin = $principal.IsInRole($adminRole)
    } catch {
        # Fallback for PowerShell versions where WindowsBuiltInRoles is not available
        $isAdmin = $principal.IsInRole("S-1-5-32-544")  # Builtin Administrators group SID
    }

    if (-not $isAdmin) {
        Write-Host "Warning: This script should be run as Administrator for best results!" -ForegroundColor Yellow
    }

    # Create output directory
    if (!(Test-Path $OutputDir)) {
        New-Item -ItemType Directory -Path $OutputDir -Force
        Write-Host "Created output directory: $OutputDir" -ForegroundColor Cyan
    }

    # Build the application first
    Write-Host "Building ArpMonitor application..." -ForegroundColor Yellow
    dotnet build "$SolutionDir\ArpMonitor.sln" -c Release --no-restore

    if ($LASTEXITCODE -ne 0) {
        throw "Application build failed"
    }

    Write-Host "Application built successfully" -ForegroundColor Green

    # Get the built files directory
    $builtFilesDir = "$SolutionDir\bin\Release\net8.0-windows"

    if (!(Test-Path $builtFilesDir)) {
        throw "Built files directory not found: $builtFilesDir"
    }

    Write-Host "Copying application files to installer source..." -ForegroundColor Yellow

    # Create temporary directory for installer source
    $tempSourceDir = "$OutputDir\InstallerSource"
    if (Test-Path $tempSourceDir) {
        Remove-Item $tempSourceDir -Recurse -Force
    }
    New-Item -ItemType Directory -Path $tempSourceDir -Force

    # Copy application files to temporary source directory
    $filesToCopy = @(
        "$builtFilesDir\ArpMonitor.exe",
        "$builtFilesDir\ArpMonitor.dll",
        "$builtFilesDir\SharpPcap.dll",
        "$builtFilesDir\PacketDotNet.dll",
        "$builtFilesDir\System.Text.Encoding.CodePages.dll",
        "$builtFilesDir\ArpMonitor.deps.json",
        "$builtFilesDir\ArpMonitor.runtimeconfig.json",
        "$builtFilesDir\appsettings.json",
        "$builtFilesDir\app.ico"
    )

    foreach ($file in $filesToCopy) {
        if (Test-Path $file) {
            $fileName = Split-Path -Leaf $file
            Copy-Item -Path $file -Destination "$tempSourceDir\$fileName" -Force
            Write-Host "Copied: $fileName" -ForegroundColor Green
        } else {
            Write-Host "Warning: File not found - $file" -ForegroundColor Yellow
        }
    }

    # Copy installer configuration files
    Copy-Item -Path "$SolutionDir\Installer\Installer.wxs" -Destination "$tempSourceDir\Installer.wxs" -Force
    Copy-Item -Path "$SolutionDir\Installer\Installer.wxi" -Destination "$tempSourceDir\Installer.wxi" -Force

    # Check if WiX tools are available
    $candlePath = "C:\Program Files (x86)\WiX Toolset v3.11\bin\candle.exe"
    $lightPath = "C:\Program Files (x86)\WiX Toolset v3.11\bin\light.exe"

    if (!(Test-Path $candlePath) -or !(Test-Path $lightPath)) {
        Write-Host "Warning: WiX tools not found in default location!" -ForegroundColor Yellow
        Write-Host "Please ensure WiX Toolset is installed and available." -ForegroundColor Yellow
        Write-Host "Expected paths:" -ForegroundColor Yellow
        Write-Host "  Candle: $candlePath" -ForegroundColor Yellow
        Write-Host "  Light:  $lightPath" -ForegroundColor Yellow
        throw "WiX tools not found"
    }

    # Compile the WiX source file
    Write-Host "Compiling WiX source..." -ForegroundColor Yellow
    & "$candlePath" "$tempSourceDir\Installer.wxs" -out "$OutputDir\Installer.wixobj"

    if ($LASTEXITCODE -ne 0) {
        throw "WiX compilation failed"
    }

    Write-Host "WiX source compiled successfully" -ForegroundColor Green

    # Link the object file to create MSI
    Write-Host "Creating MSI installer..." -ForegroundColor Yellow
    & "$lightPath" "$OutputDir\Installer.wixobj" -out "$OutputDir\ArpMonitor.msi"

    if ($LASTEXITCODE -ne 0) {
        throw "MSI creation failed"
    }

    Write-Host "MSI installer created successfully: $OutputDir\ArpMonitor.msi" -ForegroundColor Green

    # Clean up temporary files
    Remove-Item $tempSourceDir -Recurse -Force

    Write-Host "Installer build completed successfully!" -ForegroundColor Green
    Write-Host "Location: $OutputDir\ArpMonitor.msi" -ForegroundColor Cyan

} catch {
    Write-Host "Installer build failed with error: $($_.Exception.Message)" -ForegroundColor Red
    Write-Host "Error details: $($_.Exception.ToString())" -ForegroundColor Red
    exit 1
}