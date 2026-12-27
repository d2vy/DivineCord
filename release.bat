@echo off
rem Signs the installer you built with build.bat and publishes it as a GitHub release.
rem Needs: Python + "pip install cryptography", the GitHub CLI (https://cli.github.com, "gh auth login" once),
rem and DIVINECORD-UPDATE-PRIVATE-KEY.txt (keep it OUT of this folder's Git repo).
setlocal
cd /d "%~dp0"
set VERSION=0.9.0
set KEY=%~dp0..\DIVINECORD-UPDATE-PRIVATE-KEY.txt
if not exist "%KEY%" set /p KEY=Path to DIVINECORD-UPDATE-PRIVATE-KEY.txt: 
if not exist DivineCordSetup-%VERSION%.exe (
  echo Run build.bat first: DivineCordSetup-%VERSION%.exe is missing.
  pause
  exit /b 1
)
python tools\sign-release.py DivineCordSetup-%VERSION%.exe %VERSION% "%KEY%"
if errorlevel 1 (
  pause
  exit /b 1
)
gh release create v%VERSION% DivineCordSetup-%VERSION%.exe DivineCordSetup-%VERSION%.exe.sha256 DivineCordSetup-%VERSION%.exe.sig --repo d2vy/DivineCord --title "DivineCord %VERSION%" --notes "DivineCord %VERSION%. See the Updates page inside the app for what is new."
pause
