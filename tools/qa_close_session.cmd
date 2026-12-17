@echo off
setlocal
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0qa_close_session.ps1" %*
exit /b %ERRORLEVEL%