@echo off
rem Double-click: extracts the default log J:\7\vodka-win64\mods\vicki-mod.log
rem Drag vicki-mod.log (one or more files) onto this .bat file to use another log.
rem A report named vicki-mod-report.txt is written next to each log.
setlocal
set "PS1=%~dp0extract-log.ps1"
if not exist "%PS1%" (
  echo extract-log.ps1 not found next to this batch file.
  pause
  exit /b 1
)
if "%~1"=="" (
  powershell -NoProfile -ExecutionPolicy Bypass -File "%PS1%"
  echo.
  pause
  exit /b
)

:loop
if "%~1"=="" goto done
powershell -NoProfile -ExecutionPolicy Bypass -File "%PS1%" "%~1"
shift
goto loop

:done
echo.
pause
