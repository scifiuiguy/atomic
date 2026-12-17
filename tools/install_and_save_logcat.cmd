@echo off
setlocal
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0install_and_save_logcat.ps1" %*
exit /b %ERRORLEVEL%