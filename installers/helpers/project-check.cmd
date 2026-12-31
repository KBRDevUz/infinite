@echo off
setlocal
if "%~1"=="" (echo Usage: project-check.cmd project-folder & exit /b 2)
"%~dp0..\inf.exe" check "%~1" || exit /b 1
"%~dp0..\inf.exe" lock "%~1" || exit /b 1
"%~dp0..\inf.exe" run-opt "%~1"
