@echo off
rem DivineCord v0.9.0 - builds the Windows installer: DivineCordSetup-0.9.0.exe
setlocal
cd /d "%~dp0"
where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust is not installed. Run install-tools.bat first, close it, then run build.bat again.
  pause
  exit /b 1
)
rustup update stable
call build-installer.cmd
if errorlevel 1 (
  echo Build failed. Scroll up for the first error.
  pause
  exit /b 1
)
for %%F in (dist\*Setup*.exe) do copy /y "%%F" "DivineCordSetup-0.9.0.exe" >nul
echo.
echo Done: DivineCordSetup-0.9.0.exe  - run it to install DivineCord.
pause
