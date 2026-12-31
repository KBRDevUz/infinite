@echo off
setlocal
cd /d "%USERPROFILE%"
"%~dp0inf.exe" shell
if errorlevel 1 pause
