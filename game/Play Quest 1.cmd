@echo off
setlocal
cd /d "%~dp0"
if not exist "target\debug\val_etf.exe" (
    echo The game is not built yet. Run cargo build -p val_etf from game.
    pause
    exit /b 1
)
"target\debug\val_etf.exe" --host harbour_front --live --offline --mission q1_nobody_home
if errorlevel 1 pause
