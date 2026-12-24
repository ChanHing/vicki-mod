@echo off
rem Installs Vicki Mod Native for LarpSandwich Native (Hustler): copies
rem vicki-mod-native.dll into bin\mods beside larp.exe, which larp.exe always
rem loads (with or without the launcher). Drag your LarpSandwich folder (the
rem one with LarpSandwich.exe or bin\larp.exe) onto this script, or run it and
rem paste the folder's path. Nothing else is changed.
rem To remove the mod, delete that file again.
setlocal
set "MOD=vicki-mod-native.dll"
set "FROM=%~dp0for-LarpSandwichNative\%MOD%"
if not exist "%FROM%" goto nofile

set "WHERE=%~1"
if not defined WHERE goto ask
goto find

:ask
echo.
echo Where is LarpSandwich Native? Paste the path of its folder (the one with
echo LarpSandwich.exe, or the bin folder with larp.exe) and press Enter.
echo You can also drag the folder onto this script instead.
echo.
set /p "WHERE=LarpSandwich folder: "
if not defined WHERE goto nowhere

:find
set "WHERE=%WHERE:"=%"
set "TARGET="
if exist "%WHERE%\LarpSandwich.exe" set "TARGET=%WHERE%"
if not defined TARGET if exist "%WHERE%\bin\larp.exe" set "TARGET=%WHERE%"
if not defined TARGET if /i "%~nx1"=="LarpSandwich.exe" if exist "%~1" set "TARGET=%~dp1"
if not defined TARGET if /i "%~nx1"=="larp.exe" if exist "%~1" set "TARGET=%~dp1"
if not defined TARGET goto nowhere
if "%TARGET:~-1%"=="\" set "TARGET=%TARGET:~0,-1%"
if exist "%TARGET%\larp.exe" if not exist "%TARGET%\bin\larp.exe" set "TARGET=%TARGET%\.."
for %%I in ("%TARGET%") do set "TARGET=%%~fI"
if not exist "%TARGET%\bin" goto nowhere
set "MODS=%TARGET%\bin\mods"

if not exist "%MODS%" mkdir "%MODS%"
if not exist "%MODS%" goto nofolder
copy /y "%FROM%" "%MODS%\%MOD%" >nul
if errorlevel 1 goto nocopy

echo.
echo Installed:  %MODS%\%MOD%
echo.
echo Start LarpSandwich as usual (leave LARP_NO_MODS unset) and press F5 in the game.
echo vicki-mod-native.ini and vicki-mod-native.log are written beside the DLL in bin\mods.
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
if defined WHERE echo No LarpSandwich.exe or bin\larp.exe was found there:
if defined WHERE echo   %WHERE%
if not defined WHERE echo No folder was given.
echo Give the LarpSandwich folder (the one with LarpSandwich.exe or bin\larp.exe).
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
