@echo off
rem FOR THE AGENT, not for Flah: builds Slimehedron.vst3, checks it like a DAW would (the test host), then packages
rem downloads\Slimehedron-Setup.exe (the installer) and downloads\Slimehedron-VST3.zip (the plugin to copy in by hand)
rem at the repo root, which the site publishes. Needs Rust, CMake, Visual Studio's C++ tools and Inno Setup 6.
setlocal
cd /d "%~dp0"
cmake -S vst3 -B target\vst3 -A x64 -Wno-dev || goto :fail
cmake --build target\vst3 --config Release || goto :fail
target\vst3\Release\slimehedron-vst3-test.exe target\vst3\Release\Slimehedron.vst3 || goto :fail

set ISCC=%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe
if not exist "%ISCC%" set ISCC=%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe
"%ISCC%" /Q installer\slimehedron.iss || goto :fail

if not exist ..\downloads mkdir ..\downloads
copy /Y target\dist\Slimehedron-Setup.exe ..\downloads\Slimehedron-Setup.exe >nul || goto :fail
powershell -NoProfile -Command "Compress-Archive -Force -Path 'target\vst3\Release\Slimehedron.vst3' -DestinationPath '..\downloads\Slimehedron-VST3.zip'" || goto :fail
echo made downloads\Slimehedron-Setup.exe and downloads\Slimehedron-VST3.zip
exit /b 0

:fail
echo MAKE-INSTALLER FAILED
exit /b 1
