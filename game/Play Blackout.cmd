@echo off
setlocal
cd /d "C:\vetf-target\play-blackout"
if not exist "C:\vetf-target\play-blackout\val_etf.exe" (
    echo The game is not built yet. Ask Claude for a new build.
    pause
    exit /b 1
)
"C:\vetf-target\play-blackout\val_etf.exe" --host harbour_front --live --offline --mission t1_blackout
if errorlevel 1 pause
