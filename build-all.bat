@echo off
rem Builds the Windows installer into release\<version>\ and signs SHA256SUMS.txt. No Android build.
rem   build-all.bat           build with a pause at the end
rem   build-all.bat nopause   for make-release.bat
rem   build-all.bat verify    npm run verify with ..\fuwa-core checked (needs ..\fuwa-dev)
setlocal
set "HERE=%~dp0"
set "MODE=%~1"
if "%HERE:~-1%"=="\" set "HERE=%HERE:~0,-1%"
if /i "%MODE%"=="verify" (
  python3 "%HERE%\..\fuwa-dev\tools\shared\layout.py" verify "%HERE%"
  exit /b %errorlevel%
)
for /f "usebackq delims=" %%L in (`powershell -NoProfile -ExecutionPolicy Bypass -File "%HERE%\..\fuwa-dev\tools\shared\read-manifest.ps1" -AppRoot "%HERE%"`) do set "MANIFEST=%%L"
for /f "tokens=1,2,3 delims=|" %%a in ("%MANIFEST%") do (
  set "SLUG=%%a"
  set "NAME=%%b"
  set "REPO=%%c"
)
if not defined SLUG (
  echo   Could not read fuwa-app.json.
  exit /b 1
)
set "APP=%HERE%\app"
set "NSIS=%APP%\src-tauri\target\release\bundle\nsis"
title %NAME%: build for release
if exist "%USERPROFILE%\.cargo\bin\cargo.exe" set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
where npm >nul 2>nul
if errorlevel 1 (
  echo   Node.js was not found. Install it from nodejs.org, then try again.
  goto fail
)
where cargo >nul 2>nul
if errorlevel 1 (
  echo   Rust was not found. Install it from rustup.rs, then try again.
  goto fail
)
if not exist "%HERE%\..\fuwa-core\src" (
  where gh >nul 2>nul && gh repo clone Novuchuu/fuwa-core "%HERE%\..\fuwa-core"
)
if not exist "%HERE%\..\fuwa-core\src" (
  echo   ..\fuwa-core is missing. Put the fuwa-core folder next to this repo.
  goto fail
)
cd /d "%APP%"
set "VER="
for /f "delims=" %%v in ('node -p "require('./package.json').version"') do set "VER=%%v"
if not defined VER goto fail
set "REL=%HERE%\release\%VER%"
echo.
echo   Building %NAME% %VER%: the Windows installer.
echo   Using ..\fuwa-core
echo   This takes a while the first time. Leave this window open.
echo.
echo   [1/2] Packages
call npm install --no-audit --no-fund
if errorlevel 1 goto fail
echo.
echo   [2/2] Windows installer
if exist "%NSIS%\*-setup.exe" del /q "%NSIS%\*-setup.exe"
call npm run tauri build -- --bundles nsis
if errorlevel 1 goto fail
set "SETUP="
for %%f in ("%NSIS%\*-setup.exe") do set "SETUP=%%f"
if not defined SETUP goto fail
if not exist "%REL%" mkdir "%REL%"
copy /y "%SETUP%" "%REL%\%SLUG%-%VER%-setup.exe" >nul
powershell -NoProfile -Command "Get-FileHash -Algorithm SHA256 -LiteralPath '%REL%\%SLUG%-%VER%-setup.exe' | ForEach-Object { $_.Hash.ToLower() + '  ' + (Split-Path $_.Path -Leaf) } | Set-Content -Encoding ascii -LiteralPath '%REL%\SHA256SUMS.txt'"
if errorlevel 1 (
  echo   Could not write SHA256SUMS.txt.
  goto signfail
)
call "%HERE%\..\fuwa-dev\tools\shared\sign-sums.bat" "%HERE%" "%REL%"
if errorlevel 1 goto signfail
echo.
echo   Done. In release\%VER%:
echo     %SLUG%-%VER%-setup.exe
echo     SHA256SUMS.txt
echo     SHA256SUMS.txt.minisig
echo.
if /i not "%MODE%"=="nopause" pause
exit /b 0

:signfail
echo.
echo   Stopped: SHA256SUMS.txt was not signed. This is not a release.
echo.
if /i not "%MODE%"=="nopause" pause
exit /b 1

:fail
echo.
echo   Something went wrong; see above. Nothing in release\%VER% was changed.
echo.
if /i not "%MODE%"=="nopause" pause
exit /b 1