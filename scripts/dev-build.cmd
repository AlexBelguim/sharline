@echo off
rem dev-build: node tools\dev.mjs build (docs/dev/WORKFLOW.md)
node "%~dp0..\tools\dev.mjs" build %*
