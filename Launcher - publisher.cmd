@echo off
rem Start the SHARD/LINE launcher in publisher mode, built from this repo.
rem It builds the launcher (cargo build --release -p vetf_launcher), copies it to
rem %LOCALAPPDATA%\SHARDLINE\publisher and starts that copy, so the launcher's own
rem BUILD and PUBLISH and "Build friend launcher" can rebuild target\release while it runs.
setlocal
rem The Cargo workspace is the game folder next to this file.
cd /d "%~dp0game"

echo Building the launcher...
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
copy /y "%OUT%\shardline_launcher.exe" "%RUN%\SHARDLINE Launcher.exe" >nul
if errorlevel 1 (
    echo Could not copy the launcher. Is the publisher launcher still open? Close it and run this again.
    pause
    exit /b 1
)
start "" "%RUN%\SHARDLINE Launcher.exe" --publisher
