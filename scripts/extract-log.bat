@echo off
rem Double-click this to extract the needed fields from vicki-mod.log.
rem The report is printed and saved as vicki-mod-report.txt beside the log.
setlocal
set "PS=%~dp0extract-log.ps1"
if not exist "%PS%" (
  echo extract-log.ps1 not found next to this batch file.
  pause
  exit /b 1
)
where powershell >nul 2>nul
if errorlevel 1 (
  echo PowerShell is required but was not found on PATH.
  pause
  exit /b 1
)
powershell -NoProfile -ExecutionPolicy Bypass -File "%PS%" %*
echo.
pause
