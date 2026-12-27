@echo off
rem Step 1: installs everything DivineCord needs to be built (once). Needs internet, takes 10-20 minutes.
echo Installing build tools. Accept any prompts. This can take a while...
echo.
winget install -e --id Rustlang.Rustup
winget install -e --id Kitware.CMake
winget install -e --id LLVM.LLVM
winget install -e --id NASM.NASM
winget install -e --id Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
echo.
echo All done. CLOSE this window, then run build.bat (a new window is needed to see the new tools).
pause
