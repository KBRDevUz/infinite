@echo off
setlocal
if "%~1"=="" (echo Usage: verify-project.cmd source-or-project & exit /b 2)
"%~dp0..\inf.exe" inspect "%~1" || exit /b 1
"%~dp0..\inf.exe" verify "%~1" --native
