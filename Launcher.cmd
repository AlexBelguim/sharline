@echo off
rem Start the installed SHARD/LINE publisher launcher (%LOCALAPPDATA%\SHARDLINE\publisher), as its Desktop and Start
rem Menu shortcuts do. If it is not installed on this PC yet, build and install it first ("Launcher - publisher.cmd",
rem which also makes the shortcuts). Run "Launcher - publisher.cmd" yourself after the launcher's own code changed.
setlocal
set "RUN=%LOCALAPPDATA%\SHARDLINE\publisher\SHARDLINE Launcher.exe"
if exist "%RUN%" (
    start "" "%RUN%" --publisher
) else (
    echo The publisher launcher isn't installed on this PC yet. Building and installing it first...
    call "%~dp0Launcher - publisher.cmd"
)
