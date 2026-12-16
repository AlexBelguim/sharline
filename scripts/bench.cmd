@echo off
rem bench: node tools\dev.mjs bench (docs/dev/WORKFLOW.md)
node "%~dp0..\tools\dev.mjs" bench %*
