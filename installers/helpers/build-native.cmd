@echo off
setlocal
if "%~2"=="" (echo Usage: build-native.cmd input output.exe & exit /b 2)
"%~dp0..\inf.exe" check "%~1" || exit /b 1
"%~dp0..\inf.exe" build-native "%~1" -o "%~2"
