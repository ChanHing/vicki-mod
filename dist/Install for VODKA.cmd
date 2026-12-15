@echo off
rem Installs the Vicki Mod for VODKA: makes the "mods" folder next to vodka.exe if there is none
rem and copies vicki-mod.dll into it. Drag your VODKA folder (or vodka.exe) onto this script, or
rem run it and paste the folder's path. Nothing else is changed. To remove the mod, delete that
rem file again.
setlocal
set "MOD=vicki-mod.dll"
set "FROM=%~dp0for-Darner\%MOD%"
if not exist "%FROM%" goto nofile

set "WHERE=%~1"
if not defined WHERE goto ask
goto find

:ask
echo.
echo Where is VODKA? Paste the path of its folder (the one with vodka.exe) and press Enter.
echo You can also drag the folder onto this script instead.
echo.
set /p "WHERE=VODKA folder: "
if not defined WHERE goto nowhere

:find
set "WHERE=%WHERE:"=%"
set "TARGET="
if exist "%WHERE%\vodka.exe" set "TARGET=%WHERE%"
if not defined TARGET if /i "%~nx1"=="vodka.exe" if exist "%~1" set "TARGET=%~dp1"
if not defined TARGET goto nowhere
if "%TARGET:~-1%"=="\" set "TARGET=%TARGET:~0,-1%"
set "MODS=%TARGET%\mods"

if not exist "%MODS%" mkdir "%MODS%"
if not exist "%MODS%" goto nofolder
copy /y "%FROM%" "%MODS%\%MOD%" >nul
if errorlevel 1 goto nocopy

echo.
echo Installed:  %MODS%\%MOD%
echo.
echo Start VODKA as usual (enable vicki-mod.dll on its Mods page if asked) and press F5 in the game.
echo Kerosene can stay installed: use Kerosene's Wardrobe / Body Shape as usual; do NOT pick Vicki
echo in Kerosene's Wear Their Look or Model Changer while using this mod.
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
if defined WHERE echo No vodka.exe was found there:
if defined WHERE echo   %WHERE%
if not defined WHERE echo No folder was given.
echo Give the VODKA folder that holds vodka.exe.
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
