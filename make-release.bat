@echo off
rem Publishes a GitHub release with the Windows installer and signed SHA256SUMS (no Android build).
rem   make-release.bat           fetch main, build, publish
rem   make-release.bat nobuild   publish release\<version>\ after build-all.bat
rem Needs Git, the GitHub CLI, and ..\fuwa-dev\tools\shared\ on the PC. See AGENTS.md Release.
setlocal
set "HERE=%~dp0"
set "MODE=%~1"
if "%HERE:~-1%"=="\" set "HERE=%HERE:~0,-1%"
set "SHARED=%HERE%\..\fuwa-dev\tools\shared"
for /f "usebackq delims=" %%L in (`powershell -NoProfile -ExecutionPolicy Bypass -File "%SHARED%\read-manifest.ps1" -AppRoot "%HERE%"`) do set "MANIFEST=%%L"
for /f "tokens=1,2,3 delims=|" %%a in ("%MANIFEST%") do (
  set "SLUG=%%a"
  set "NAME=%%b"
  set "REPO=%%c"
)
if not defined SLUG (
  echo   Could not read fuwa-app.json.
  exit /b 1
)
title %NAME%: make a release
cd /d "%HERE%"

where git >nul 2>nul
if errorlevel 1 (
  echo   Git is not installed. Install Git and the GitHub CLI, then try again.
  goto fail
)
where gh >nul 2>nul
if errorlevel 1 (
  echo   The GitHub CLI is not installed. Install GitHub.cli, then try again.
  goto fail
)
gh auth status >nul 2>nul
if errorlevel 1 (
  echo   Sign in to GitHub first.
  gh auth login --hostname github.com --git-protocol https --web
  if errorlevel 1 goto fail
)
gh auth setup-git >nul 2>nul

if not exist "%HERE%\.git" (
  echo   First time: linking this folder to GitHub.
  git init -q -b main
  git remote add origin https://github.com/%REPO%.git
)
echo   Getting the latest code from GitHub...
git fetch -q origin main
if errorlevel 1 (
  echo   Could not reach GitHub.
  goto fail
)
git rev-parse -q --verify HEAD >nul 2>nul
if errorlevel 1 git reset -q origin/main
set "CHANGED="
for /f "delims=" %%f in ('git status --porcelain --untracked-files=no') do set "CHANGED=1"
if defined CHANGED (
  echo.
  echo   Local changes differ from GitHub:
  git status --short --untracked-files=no
  echo.
  echo   A release must be built from exactly what is on GitHub.
  choice /m "  Replace them with GitHub's version"
  if errorlevel 2 goto fail
  git reset -q --hard origin/main
) else (
  git merge -q --ff-only origin/main
  if errorlevel 1 git reset -q --hard origin/main
)
for /f "delims=" %%s in ('git rev-parse HEAD') do set "SHA=%%s"

set "VER="
for /f "delims=" %%v in ('node -p "require('./app/package.json').version"') do set "VER=%%v"
if not defined VER (
  echo   Could not read the version from app\package.json.
  goto fail
)
gh release view v%VER% --repo %REPO% >nul 2>nul
if not errorlevel 1 (
  echo.
  echo   Version %VER% is already on GitHub. Bump the version first ^(AGENTS.md Release^).
  goto fail
)
set "REL=%HERE%\release\%VER%"
if not exist "%REL%" mkdir "%REL%"
set "NOTES=%REL%\notes.md"
powershell -NoProfile -ExecutionPolicy Bypass -File "%HERE%\tools\release-notes.ps1" -AppRoot "%HERE%" -Version %VER% -Out "%NOTES%"
if errorlevel 1 (
  echo   CHANGELOG.md has no section for %VER% yet. Add one first.
  goto fail
)

if /i not "%MODE%"=="nobuild" (
  call "%HERE%\build-all.bat" nopause
  if errorlevel 1 goto fail
)
for %%f in ("%SLUG%-%VER%-setup.exe" "SHA256SUMS.txt" "SHA256SUMS.txt.minisig") do (
  if not exist "%REL%\%%~f" (
    echo   %%~f is missing from release\%VER%. Run build-all.bat or make-release without nobuild.
    goto fail
  )
)
call "%SHARED%\sign-sums.bat" "%HERE%" "%REL%" verify
if errorlevel 1 goto fail

echo.
echo   Ready: %NAME% %VER%
echo     release\%VER%\%SLUG%-%VER%-setup.exe
echo     release\%VER%\SHA256SUMS.txt
echo     release\%VER%\SHA256SUMS.txt.minisig
echo   Notes: release\%VER%\notes.md  ^(from CHANGELOG.md^)
echo   Code: %SHA:~0,7% on main
echo.
choice /m "  Publish it on GitHub now"
if errorlevel 2 (
  echo   Not published. Run "make-release.bat nobuild" when you are ready.
  goto fail
)
gh release create v%VER% --repo %REPO% --target %SHA% --title "%NAME% %VER%" --notes-file "%NOTES%" "%REL%\%SLUG%-%VER%-setup.exe" "%REL%\SHA256SUMS.txt" "%REL%\SHA256SUMS.txt.minisig"
if errorlevel 1 goto fail
echo.
echo   Published: https://github.com/%REPO%/releases/tag/v%VER%
echo.
pause
exit /b 0

:fail
echo.
pause
exit /b 1