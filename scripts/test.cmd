@echo off
rem test: node tools\dev.mjs test (docs/dev/WORKFLOW.md)
node "%~dp0..\tools\dev.mjs" test %*
