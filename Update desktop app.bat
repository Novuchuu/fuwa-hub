@echo off
rem Rebuilds Fuwa Hub after the code in the app folder has changed and installs the new version.
rem
start "" conhost.exe --headless powershell.exe -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File "%~dp0tools\updater.ps1"
