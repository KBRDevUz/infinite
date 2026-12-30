@echo off
setlocal
if "%~1"=="" (echo Usage: offline-project.cmd project & exit /b 2)
set "INFINITE_CACHE_MODE=offline"
"%~dp0..\inf.exe" check "%~1" || exit /b 1
"%~dp0..\inf.exe" run-opt "%~1"
