@echo off
setlocal
title Clancy - Series S (Keyboard + Mouse)
set "CLANCY_ROOT=%~dp0"
if "%CLANCY_ROOT:~-1%"=="\" set "CLANCY_ROOT=%CLANCY_ROOT:~0,-1%"

if not exist "%CLANCY_ROOT%\game-dir.txt" (
    echo ERROR: game-dir.txt not found!
    echo Please run 1-Select-Game-Folder.bat first to choose your game folder.
    pause
    exit /b 1
)

rem game-dir.txt is UTF-8 (written by 1-Select-Game-Folder.bat): read it with code page 65001, then restore.
set "CLANCY_OLD_CP="
for /f "tokens=2 delims=:." %%c in ('chcp') do set /a "CLANCY_OLD_CP=%%c"
chcp 65001 >nul
set /p "CLANCY_GAME_DIR="<"%CLANCY_ROOT%\game-dir.txt"
if defined CLANCY_OLD_CP chcp %CLANCY_OLD_CP% >nul
set "CLANCY_GAME_DIR=%CLANCY_GAME_DIR:"=%"
if "%CLANCY_GAME_DIR:~-1%"=="\" set "CLANCY_GAME_DIR=%CLANCY_GAME_DIR:~0,-1%"
set "CLANCY_GAME_EXE=%CLANCY_GAME_DIR%\game_scarlett_master.exe"

if not exist "%CLANCY_GAME_EXE%" (
    echo ERROR: game_scarlett_master.exe not found at:
    echo   %CLANCY_GAME_EXE%
    echo Please re-run 1-Select-Game-Folder.bat and pick the correct folder.
    pause
    exit /b 1
)

if not exist "%CLANCY_ROOT%\cache" mkdir "%CLANCY_ROOT%\cache"
if not exist "%CLANCY_ROOT%\data" mkdir "%CLANCY_ROOT%\data"
if not exist "%CLANCY_ROOT%\logs" mkdir "%CLANCY_ROOT%\logs"
if not exist "%CLANCY_ROOT%\mods" mkdir "%CLANCY_ROOT%\mods"

set "CLANCY_CACHE_DIR=%CLANCY_ROOT%\cache"
set "CLANCY_DATA_DIR=%CLANCY_ROOT%\data"
set "CLANCY_DLSS_PATH=%CLANCY_ROOT%\bin\dlss"
set "CLANCY_FSR_PATH=%CLANCY_ROOT%\bin\fsr"
set "CLANCY_SHADER_REPLACE=%CLANCY_ROOT%\bin\shader-replace"
set "CLANCY_CONTROLS=mnk"
set "CLANCY_CONTROLS_INI=%CLANCY_ROOT%\controls.ini"
set "CLANCY_PROMPTS=keys"
set "CLANCY_MOUSE_CAMERA=direct"
set "CLANCY_KEYBOARD_DRIVING=1"
set "CLANCY_VEHICLE_AUTO_CENTER=0"
set "CLANCY_DISPLAY_MODE=borderless"
set "CLANCY_PRELOAD_THREADS=high"

echo Starting Clancy (Series S, Keyboard + Mouse)...
echo Game:     %CLANCY_GAME_DIR%
echo Mode:     Keyboard + Mouse (PC key prompts, direct 1:1 mouse, keyboard driving)
echo Data:     %CLANCY_DATA_DIR%
echo Cache:    %CLANCY_CACHE_DIR%
echo In-game:  F10 = Settings, F9 = Overlay, F7 = 1st-Person, Alt+Enter = Fullscreen
echo.

pushd "%CLANCY_ROOT%"
powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "$log = Join-Path (Join-Path $env:CLANCY_ROOT 'logs') ('clancy-seriess-kbm-{0:yyyyMMdd-HHmmss}.log' -f (Get-Date)); Write-Host ('Log: ' + $log); & (Join-Path $env:CLANCY_ROOT 'bin\clancy.exe') run $env:CLANCY_GAME_EXE --console series-s --execute 2>&1 | Tee-Object -LiteralPath $log; exit $LASTEXITCODE"
set "RC=%ERRORLEVEL%"
popd
if not "%RC%"=="0" (
    echo.
    echo Clancy ended with code %RC%. Bundling the logs for a bug report:
    "%CLANCY_ROOT%\bin\clancy.exe" zip-logs
    echo Attach the zip named above to your report. Review it for personal information first.
    pause
)
exit /b %RC%