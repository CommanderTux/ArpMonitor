# Build the Release application and create the distributable installer package.
$ErrorActionPreference = 'Stop'
$projectDir = $PSScriptRoot
$projectFile = Join-Path $projectDir 'ArpMonitor.csproj'
$createInstaller = Join-Path $projectDir 'Installer\CreateInstaller.ps1'
$buildOutput = Join-Path $projectDir 'Installer\Output\Application'

try {
    Write-Host 'Building ArpMonitor in Release mode...' -ForegroundColor Yellow
    & dotnet build $projectFile -c Release -o $buildOutput
    if ($LASTEXITCODE -ne 0) {
        throw "dotnet build failed with exit code $LASTEXITCODE."
    }

    Write-Host 'Creating installer package...' -ForegroundColor Yellow
    & $createInstaller

    Write-Host ''
    Write-Host 'Build and packaging completed.' -ForegroundColor Green
    Write-Host "Package: $(Join-Path $projectDir 'Installer\Package')" -ForegroundColor Cyan
    Write-Host 'Double-click Install-ArpMonitor.bat in that folder and accept the Windows administrator prompt.' -ForegroundColor Cyan
} catch {
    Write-Error "Build or packaging failed: $($_.Exception.Message)"
    exit 1
}
