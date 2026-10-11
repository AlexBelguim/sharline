@echo off
rem Start the SHARD/LINE launcher (publisher mode) without rebuilding it.
rem Use "Launcher - publisher.cmd" instead after the launcher's own code has changed: it rebuilds it from the repo first.
setlocal
set "RUN=%LOCALAPPDATA%\SHARDLINE\publisher\SHARDLINE Launcher.exe"
if exist "%RUN%" (
    start "" "%RUN%" --publisher
) else (
    echo The launcher hasn't been built on this PC yet. Building it first...
    call "%~dp0Launcher - publisher.cmd"
)
