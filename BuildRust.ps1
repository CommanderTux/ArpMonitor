$ErrorActionPreference = 'Stop'

$projectDirectory = Join-Path $PSScriptRoot 'rust-port'
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw 'Rust is not installed. Install the stable Rust toolchain with rustup, then rerun this script.'
}
$targetArchitecture = switch ($env:PROCESSOR_ARCHITECTURE) {
    'ARM64' { 'ARM64' }
    'x86' { 'x86' }
    default { 'x64' }
}
if (-not $env:VCToolsInstallDir -or -not (Get-Command link.exe -ErrorAction SilentlyContinue)) {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (-not (Test-Path $vswhere)) {
        throw 'Visual Studio C++ Build Tools are not installed. Install the MSVC C++ build tools and Windows SDK first.'
    }
    $visualStudioPath = (& $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath | Select-Object -First 1)
    if (-not $visualStudioPath) {
        throw 'Visual Studio C++ Build Tools are not installed. Install the MSVC C++ build tools and Windows SDK first.'
    }
    $vsDevCmd = Join-Path $visualStudioPath 'Common7\Tools\VsDevCmd.bat'
    $vcCommand = 'call "{0}" -no_logo -arch={1} -host_arch=x64 && set' -f $vsDevCmd, $targetArchitecture
    $vcEnvironmentLines = & $env:ComSpec /d /s /c $vcCommand
    if ($LASTEXITCODE -ne 0) {
        throw 'Could not initialize the Visual Studio C++ build environment.'
    }
    foreach ($line in $vcEnvironmentLines) {
        $separator = $line.IndexOf('=')
        if ($separator -gt 0) {
            $name = $line.Substring(0, $separator)
            Set-Item -Path "Env:$name" -Value $line.Substring($separator + 1)
        }
    }
}
if (-not $env:NPCAP_SDK_DIR) {
    throw 'Set NPCAP_SDK_DIR to the extracted Npcap SDK folder before building the Rust port.'
}
$sdkArchitecture = switch ($targetArchitecture) {
    'ARM64' { 'ARM64' }
    'x86' { '' }
    default { 'x64' }
}
$libDirectory = Join-Path $env:NPCAP_SDK_DIR 'Lib'
if ($sdkArchitecture) {
    $libDirectory = Join-Path $libDirectory $sdkArchitecture
}
if (-not (Test-Path (Join-Path $libDirectory 'wpcap.lib'))) {
    throw "Could not find wpcap.lib under $libDirectory. Check NPCAP_SDK_DIR and the SDK architecture."
}
$env:LIBPCAP_LIBDIR = $libDirectory

Push-Location $projectDirectory
try {
    cargo build --release
    if ($LASTEXITCODE -ne 0) {
        throw "Rust build failed with exit code $LASTEXITCODE"
    }
    $releaseDirectory = Join-Path $projectDirectory 'target\release'
    Copy-Item (Join-Path $projectDirectory 'appsettings.json') $releaseDirectory -Force
    Copy-Item (Join-Path $PSScriptRoot 'LICENSE') $releaseDirectory -Force
    Copy-Item (Join-Path $projectDirectory 'THIRD-PARTY-NOTICES.md') $releaseDirectory -Force
    Write-Host "Rust executable created at: $(Join-Path $releaseDirectory 'ArpMonitor.exe')"
}
finally {
    Pop-Location
}
