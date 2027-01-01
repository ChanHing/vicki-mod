@echo off
rem Installs Vicki Mod Tequila: copies vicki-mod-tequila.dll into mods\ beside
rem tequila.exe (Tequila's Native PC renderer, the main target), or into
rem bin\mods beside larp.exe for the Hustler hosts LarpSandwich Native and
rem Anachronic. Each host always loads that folder (with or without its
rem launcher). Drag your Tequila / LarpSandwich / Anachronic folder (or the
rem exe) onto this script, or run it and paste the folder's path. Nothing else
rem is changed. To remove the mod, delete that file again.
setlocal
set "MOD=vicki-mod-tequila.dll"
set "FROM=%~dp0for-Tequila\%MOD%"
if not exist "%FROM%" goto nofile

set "WHERE=%~1"
if not defined WHERE goto ask
goto find

:ask
echo.
echo Where is Tequila, LarpSandwich Native or Anachronic? Paste the path of
echo its folder (the Tequila root with tequila.exe and native\tequila.exe,
echo LarpSandwich.exe, or bin\larp.exe) and press Enter.
echo You can also drag the folder (or the exe) onto this script instead.
echo.
set /p "WHERE=Game folder: "
if not defined WHERE goto nowhere

:find
set "WHERE=%WHERE:"=%"
set "TARGET="
rem Tequila: root folder with tequila.exe and the native folder beside it.
if exist "%WHERE%\tequila.exe" if exist "%WHERE%\native\tequila.exe" set "TARGET=%WHERE%"
if not defined TARGET if /i "%~nx1"=="tequila.exe" if exist "%~dp1\native\tequila.exe" set "TARGET=%~dp1"
if not defined TARGET if exist "%WHERE%\LarpSandwich.exe" set "TARGET=%WHERE%"
if not defined TARGET if exist "%WHERE%\bin\larp.exe" set "TARGET=%WHERE%"
if not defined TARGET if /i "%~nx1"=="LarpSandwich.exe" if exist "%~1" set "TARGET=%~dp1"
if not defined TARGET if /i "%~nx1"=="larp.exe" if exist "%~1" set "TARGET=%~dp1"
if not defined TARGET goto nowhere
if "%TARGET:~-1%"=="\" set "TARGET=%TARGET:~0,-1%"
if exist "%TARGET%\larp.exe" if not exist "%TARGET%\bin\larp.exe" set "TARGET=%TARGET%\.."
for %%I in ("%TARGET%") do set "TARGET=%%~fI"
if exist "%TARGET%\tequila.exe" if exist "%TARGET%\native\tequila.exe" goto tequila
if not exist "%TARGET%\bin" goto nowhere
set "MODS=%TARGET%\bin\mods"
goto have

:tequila
set "MODS=%TARGET%\mods"

:have

if not exist "%MODS%" mkdir "%MODS%"
if not exist "%MODS%" goto nofolder
copy /y "%FROM%" "%MODS%\%MOD%" >nul
if errorlevel 1 goto nocopy

echo.
echo Installed:  %MODS%\%MOD%
echo.
echo Tequila: pick Experimental: Native PC renderer in the launcher and start
echo the game as usual (leave LARP_NO_MODS unset); Classic is not supported.
echo LarpSandwich Native / Anachronic: start the game as usual.
echo Press Home in the game (the menu key; F5 is a host hotkey).
echo vicki-mod-tequila.ini and vicki-mod-tequila.log are written beside the DLL.
echo.
pause
exit /b 0

:nofile
echo.
echo The mod file is not next to this script:
echo   %FROM%
echo Unzip the whole package first, then run this again from the unzipped folder.
echo.
pause
exit /b 1

:nowhere
echo.
if defined WHERE echo No Tequila root (tequila.exe and native\tequila.exe), LarpSandwich.exe
if defined WHERE echo or bin\larp.exe was found there:
if defined WHERE echo   %WHERE%
if not defined WHERE echo No folder was given.
echo Give the Tequila root folder (tequila.exe and native\tequila.exe), the
echo LarpSandwich folder (LarpSandwich.exe or bin\larp.exe), or the Anachronic
echo folder (bin\larp.exe).
echo.
pause
exit /b 1

:nofolder
echo.
echo Could not make the folder:
echo   %MODS%
echo.
pause
exit /b 1

:nocopy
echo.
echo Could not copy the mod to:
echo   %MODS%
echo If the game is running, close it and run this again.
echo.
pause
exit /b 1
