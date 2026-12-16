@echo off
rem release-build: node tools\dev.mjs build --profile release (docs/dev/WORKFLOW.md)
node "%~dp0..\tools\dev.mjs" build --profile release %*
