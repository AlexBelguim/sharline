@echo off
rem Build the SHARD/LINE publisher launcher from this repo, install it in %LOCALAPPDATA%\SHARDLINE\publisher,
rem make or update its Desktop and Start Menu shortcuts ("SHARD/LINE Launcher (publisher)", which start it with
rem --publisher), and start it. Run this after the launcher's own code changed; otherwise the shortcut (or
rem Launcher.cmd) starts the installed copy. The copy lets the launcher's own BUILD and PUBLISH and "Build friend
rem launcher" rebuild target\release while it runs.
setlocal
chcp 65001 >nul
rem The Cargo workspace is the game folder next to this file.
cd /d "%~dp0game"

echo [1/4] Building the launcher (cargo build --release -p vetf_launcher)...
cargo build --release -p vetf_launcher
if errorlevel 1 (
    echo.
    echo Build failed, see above.
    pause
    exit /b 1
)

set "OUT=target\release"
if defined CARGO_TARGET_DIR set "OUT=%CARGO_TARGET_DIR%\release"
set "RUN=%LOCALAPPDATA%\SHARDLINE\publisher"
if not exist "%RUN%" mkdir "%RUN%"
echo [2/4] Installing it as "%RUN%\SHARDLINE Launcher.exe"
copy /y "%OUT%\shardline_launcher.exe" "%RUN%\SHARDLINE Launcher.exe" >nul
if errorlevel 1 (
    echo Could not copy the launcher. Is the publisher launcher still open? Close it and run this again.
    pause
    exit /b 1
)

echo [3/4] Desktop and Start Menu shortcuts:
set "LOG=%TEMP%\shardline-shortcuts-%RANDOM%.txt"
"%RUN%\SHARDLINE Launcher.exe" --create-shortcuts --publisher > "%LOG%" 2>&1
type "%LOG%"
del "%LOG%" >nul 2>&1

echo [4/4] Starting the publisher launcher.
start "" "%RUN%\SHARDLINE Launcher.exe" --publisher
rem A moment to read the lines above before the window closes.
timeout /t 6 >nul
