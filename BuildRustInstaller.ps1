$ErrorActionPreference = 'Stop'
$projectDirectory = Join-Path $PSScriptRoot 'rust-port'
$appExecutable = Join-Path $projectDirectory 'target\release\ArpMonitor.exe'
$installerScript = Join-Path $projectDirectory 'ArpMonitor.iss'

if (-not (Test-Path -LiteralPath $appExecutable)) {
    throw "Rust release executable not found at '$appExecutable'. Run BuildRust.ps1 first."
}

$compilerCandidates = @(
    (Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 7\ISCC.exe'),
    (Join-Path $env:ProgramFiles 'Inno Setup 7\ISCC.exe'),
    (Join-Path $env:LOCALAPPDATA 'ArpMonitor\build-dependencies\Inno Setup 7\ISCC.exe'),
    (Join-Path ${env:ProgramFiles(x86)} 'Inno Setup 6\ISCC.exe'),
    (Join-Path $env:ProgramFiles 'Inno Setup 6\ISCC.exe')
)
$compiler = $compilerCandidates | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
if (-not $compiler) {
    throw 'Inno Setup 6 or 7 is required to build the Rust Windows installer.'
}

& $compiler $installerScript
if ($LASTEXITCODE -ne 0) {
    throw "Inno Setup failed with exit code $LASTEXITCODE"
}

$installerPath = Join-Path $projectDirectory 'dist\ArpMonitor-Setup-1.0.1.exe'
Write-Host "Installer created at: $installerPath" -ForegroundColor Green
