@echo off
rem playtest-build: node tools\dev.mjs build --profile playtest (docs/dev/WORKFLOW.md)
node "%~dp0..\tools\dev.mjs" build --profile playtest %*
