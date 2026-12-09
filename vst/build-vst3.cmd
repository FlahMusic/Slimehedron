@echo off
rem Builds Slimehedron.vst3 and checks it (ADR 0015). Double-click it, or run it from any terminal.
rem Needs Rust, CMake and Visual Studio's C++ tools. The first run downloads the VST3 SDK and clap-wrapper (~1 min).
rem It does NOT install anything: copying into C:\Program Files\Common Files\VST3 needs an admin terminal (README.md).
setlocal
cd /d "%~dp0"

cmake -S vst3 -B target\vst3 -A x64 -Wno-dev || goto :fail
cmake --build target\vst3 --config Release || goto :fail

echo.
echo === checking it: notes in, the right sound out ===
target\vst3\Release\slimehedron-vst3-test.exe target\vst3\Release\Slimehedron.vst3 || goto :fail

echo.
echo Built and checked: %~dp0target\vst3\Release\Slimehedron.vst3
echo Install: copy that whole folder into C:\Program Files\Common Files\VST3 (see README.md).
pause
exit /b 0

:fail
echo.
echo BUILD OR CHECK FAILED (see above).
pause
exit /b 1
