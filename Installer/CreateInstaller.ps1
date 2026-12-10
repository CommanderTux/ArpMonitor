param(
    [string]$OutputDirectory
)

$ErrorActionPreference = 'Stop'
$installerDir = $PSScriptRoot
$projectDir = Split-Path -Parent $installerDir
$sourceDir = Join-Path $installerDir 'Output\Application'

if ([string]::IsNullOrWhiteSpace($OutputDirectory)) {
    $OutputDirectory = Join-Path $installerDir 'Package'
} elseif (-not [System.IO.Path]::IsPathRooted($OutputDirectory)) {
    $OutputDirectory = Join-Path $installerDir $OutputDirectory
}

$OutputDirectory = [System.IO.Path]::GetFullPath($OutputDirectory)
$installPath = Join-Path $OutputDirectory 'Install-ArpMonitor.bat'
$uninstallPath = Join-Path $OutputDirectory 'Uninstall-ArpMonitor.bat'

if (-not (Test-Path -LiteralPath (Join-Path $sourceDir 'ArpMonitor.exe'))) {
    throw "Release build not found at '$sourceDir'. Run BuildAndInstall.ps1 first."
}

New-Item -ItemType Directory -Path $OutputDirectory -Force | Out-Null
Write-Host "Copying application files from $sourceDir" -ForegroundColor Yellow
Copy-Item -Path (Join-Path $sourceDir '*') -Destination $OutputDirectory -Recurse -Force

$installScriptContent = @'
@echo off
setlocal
title Install ArpMonitor

net session >nul 2>&1
if not "%errorlevel%"=="0" (
    echo Requesting administrator permission...
    powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "Start-Process -FilePath '%~f0' -Verb RunAs"
    if errorlevel 1 (
        echo Could not request administrator permission.
        pause
        exit /b 1
    )
    exit /b 0
)

set "InstallDir=%ProgramFiles%\ArpMonitor"
if not exist "%~dp0ArpMonitor.exe" (
    echo ArpMonitor.exe is missing. This package may be incomplete.
    pause
    exit /b 1
)

if not exist "%InstallDir%" mkdir "%InstallDir%"
if errorlevel 1 goto :install_failed

robocopy "%~dp0" "%InstallDir%" /E /R:2 /W:1 /XF "Install-ArpMonitor.bat" "Uninstall-ArpMonitor.bat" "*.pdb" >nul
if errorlevel 8 goto :install_failed

powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "$w=New-Object -ComObject WScript.Shell; $s=$w.CreateShortcut([IO.Path]::Combine([Environment]::GetFolderPath('Desktop'),'ArpMonitor.lnk')); $s.TargetPath=Join-Path $env:ProgramFiles 'ArpMonitor\ArpMonitor.exe'; $s.WorkingDirectory=Join-Path $env:ProgramFiles 'ArpMonitor'; $s.Save()"
if errorlevel 1 goto :shortcut_failed

echo.
echo ArpMonitor was installed to "%InstallDir%".
echo A desktop shortcut has been created.
pause
exit /b 0

:shortcut_failed
echo The application files were installed, but creating the desktop shortcut failed.
echo You can start ArpMonitor from "%InstallDir%\ArpMonitor.exe".
pause
exit /b 1

:install_failed
echo Installation failed while creating the folder or copying application files.
pause
exit /b 1
'@

$uninstallScriptContent = @'
@echo off
setlocal
title Uninstall ArpMonitor

net session >nul 2>&1
if not "%errorlevel%"=="0" (
    echo Requesting administrator permission...
    powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "Start-Process -FilePath '%~f0' -Verb RunAs"
    if errorlevel 1 (
        echo Could not request administrator permission.
        pause
        exit /b 1
    )
    exit /b 0
)

powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "$p=[IO.Path]::Combine([Environment]::GetFolderPath('Desktop'),'ArpMonitor.lnk'); Remove-Item -LiteralPath $p -Force -ErrorAction SilentlyContinue"
if errorlevel 1 echo Warning: the desktop shortcut could not be removed.

set "InstallDir=%ProgramFiles%\ArpMonitor"
if exist "%InstallDir%" rmdir /S /Q "%InstallDir%"
if exist "%InstallDir%" (
    echo Could not completely remove "%InstallDir%". Close ArpMonitor and try again.
    pause
    exit /b 1
)

echo ArpMonitor has been removed.
pause
exit /b 0
'@

Set-Content -LiteralPath $installPath -Value $installScriptContent -Encoding ASCII
Set-Content -LiteralPath $uninstallPath -Value $uninstallScriptContent -Encoding ASCII

Write-Host "Installer package created in: $OutputDirectory" -ForegroundColor Green
Write-Host 'Double-click Install-ArpMonitor.bat; Windows will request administrator permission.' -ForegroundColor Cyan
