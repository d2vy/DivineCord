@echo off
rem Puts DivineCord's source on https://github.com/d2vy/DivineCord
rem You need Git (https://git-scm.com) and to be signed in to GitHub (Git asks the first time).
setlocal
cd /d "%~dp0"
where git >nul 2>nul
if errorlevel 1 (
  echo Install Git from https://git-scm.com first, then run this again.
  pause
  exit /b 1
)
if not exist .git git init -b main
git add -A
git commit -m "DivineCord 0.9.0"
git remote remove origin >nul 2>nul
git remote add origin https://github.com/d2vy/DivineCord.git
git branch -M main
git push -u origin main
echo.
echo Done. Next: run release.bat to publish the installer.
pause
