# Compatibility entry point for older project instructions.
$buildScript = Join-Path (Split-Path -Parent $PSScriptRoot) 'BuildAndInstall.ps1'
& $buildScript
if ($LASTEXITCODE -ne $null) {
    exit $LASTEXITCODE
}
