@echo off
rem check-map: node tools\dev.mjs check (docs/dev/WORKFLOW.md)
node "%~dp0..\tools\dev.mjs" check %*
