@echo off
rem Drag vicki-mod.log (one or more files) onto this .bat file.
rem A report named vicki-mod-report.txt is written next to each log.
setlocal
if "%~1"=="" (
  echo Drag vicki-mod.log onto this .bat file to extract the report.
  echo You can drag several files at once.
  echo.
  pause
  exit /b 1
)
set "PS1=%~dp0extract-log.ps1"
if not exist "%PS1%" (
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

:loop
if "%~1"=="" goto done
powershell -NoProfile -ExecutionPolicy Bypass -File "%PS1%" "%~1"
shift
goto loop

:done
echo.
pause
