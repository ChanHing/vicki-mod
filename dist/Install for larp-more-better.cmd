@echo off
rem Installs the Vicki Mod for larp-more-better (v0.8.1+): copies vicki-mod.dll into the
rem "mods" folder next to larp-launcher.exe (the highest-priority mods folder the engine
rem reads). Drag your larp-more-better folder (the one with larp-launcher.exe or bin\larp.exe)
rem onto this script, or run it and paste the folder's path. Nothing else is changed.
rem To remove the mod, delete that file again.
setlocal
set "MOD=vicki-mod.dll"
set "FROM=%~dp0for-Darner\%MOD%"
if not exist "%FROM%" goto nofile

set "WHERE=%~1"
if not defined WHERE goto ask
goto find

:ask
echo.
echo Where is larp-more-better? Paste the path of its folder (the one with
echo larp-launcher.exe, or the bin folder with larp.exe) and press Enter.
echo You can also drag the folder onto this script instead.
echo.
set /p "WHERE=larp-more-better folder: "
if not defined WHERE goto nowhere

:find
set "WHERE=%WHERE:"=%"
set "TARGET="
if exist "%WHERE%\larp-launcher.exe" set "TARGET=%WHERE%"
if not defined TARGET if exist "%WHERE%\bin\larp.exe" set "TARGET=%WHERE%"
if not defined TARGET if /i "%~nx1"=="larp-launcher.exe" if exist "%~1" set "TARGET=%~dp1"
if not defined TARGET if /i "%~nx1"=="larp.exe" if exist "%~1" set "TARGET=%~dp1"
if not defined TARGET goto nowhere
if "%TARGET:~-1%"=="\" set "TARGET=%TARGET:~0,-1%"
if /i "%~nx1"=="larp.exe" if exist "%TARGET%\larp-launcher.exe" for %%I in ("%TARGET%\..") do set "TARGET=%%~fI"
set "MODS=%TARGET%\mods"

if not exist "%MODS%" mkdir "%MODS%"
if not exist "%MODS%" goto nofolder
copy /y "%FROM%" "%MODS%\%MOD%" >nul
if errorlevel 1 goto nocopy

echo.
echo Installed:  %MODS%\%MOD%
echo.
echo Start larp-more-better as usual (no Mods page toggle is needed; leave
echo LARP_NO_MODS unset) and press F5 in the game.
echo vicki-mod.ini and vicki-mod.log are written beside the DLL in the mods folder.
echo.
echo Kerosene can stay installed: use Kerosene's Wardrobe / Body Shape as usual.
echo Kerosene 0.13.1+'s Wear Their Look is safe; do NOT pick Vicki in
echo Kerosene's Model Changer.
if exist "%LOCALAPPDATA%\larp\mods\%MOD%" echo.
if exist "%LOCALAPPDATA%\larp\mods\%MOD%" echo Note: an older %MOD% also sits in
if exist "%LOCALAPPDATA%\larp\mods\%MOD%" echo   %LOCALAPPDATA%\larp\mods
if exist "%LOCALAPPDATA%\larp\mods\%MOD%" echo   The install folder's mods copy wins; delete the old one to avoid confusion.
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
if defined WHERE echo No larp-launcher.exe or bin\larp.exe was found there:
if defined WHERE echo   %WHERE%
if not defined WHERE echo No folder was given.
echo Give the larp-more-better folder (the one with larp-launcher.exe or bin\larp.exe).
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
