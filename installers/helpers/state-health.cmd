@echo off
setlocal
"%~dp0..\inf.exe" paths --init || exit /b 1
"%~dp0..\inf.exe" cache status || exit /b 1
"%~dp0..\inf.exe" cache verify || exit /b 1
"%~dp0..\inf.exe" diagnostics status || exit /b 1
"%~dp0..\inf.exe" diagnostics report
