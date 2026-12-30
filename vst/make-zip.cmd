@echo off
rem FOR THE AGENT, not for Flah: builds Slimehedron.vst3, checks it like a DAW would (the test host), then packages it
rem twice from the same files (target\zip) into downloads\ at the repo root, which the site publishes:
rem   Slimehedron-Setup.exe   the installer (installer\slimehedron.iss), tested by installer\test-installer.ps1
rem   Slimehedron-VST3.zip    to copy in by hand; it mirrors C:\Program Files\Common Files
rem Needs Rust, CMake, Visual Studio's C++ tools and Inno Setup 6 (winget install JRSoftware.InnoSetup).
setlocal
cd /d "%~dp0"
cmake -S vst3 -B target\vst3 -A x64 -Wno-dev || goto :fail
cmake --build target\vst3 --config Release || goto :fail
target\vst3\Release\slimehedron-vst3-test.exe target\vst3\Release\Slimehedron.vst3 || goto :fail

set STAGE=target\zip
if exist %STAGE% rmdir /s /q %STAGE%
mkdir %STAGE%\VST3 || goto :fail
mkdir %STAGE%\MTS-ESP || goto :fail
xcopy /E /I /Q /Y target\vst3\Release\Slimehedron.vst3 %STAGE%\VST3\Slimehedron.vst3 >nul || goto :fail
if not exist %STAGE%\VST3\Slimehedron.vst3\Contents\Resources mkdir %STAGE%\VST3\Slimehedron.vst3\Contents\Resources
copy /Y ..\LICENSE.txt %STAGE%\VST3\Slimehedron.vst3\Contents\Resources\LICENSE.txt >nul || goto :fail
copy /Y installer\THIRD-PARTY-NOTICES.txt %STAGE%\VST3\Slimehedron.vst3\Contents\Resources\ >nul || goto :fail
copy /Y installer\mts\LICENSE-MTS-ESP.txt %STAGE%\VST3\Slimehedron.vst3\Contents\Resources\ >nul || goto :fail
copy /Y installer\mts\LIBMTS.dll %STAGE%\MTS-ESP\ >nul || goto :fail
copy /Y installer\mts\LICENSE-MTS-ESP.txt %STAGE%\MTS-ESP\ >nul || goto :fail
copy /Y installer\README.txt %STAGE%\README.txt >nul || goto :fail

if not exist ..\downloads mkdir ..\downloads
powershell -NoProfile -Command "Compress-Archive -Force -Path 'target\zip\*' -DestinationPath '..\downloads\Slimehedron-VST3.zip'" || goto :fail

set ISCC=%LOCALAPPDATA%\Programs\Inno Setup 6\ISCC.exe
if not exist "%ISCC%" set ISCC=%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe
set VER=
for /f "tokens=2 delims== " %%v in ('findstr /b /c:"version = " Cargo.toml') do set VER=%%~v
"%ISCC%" /Q /DAppVersion=%VER% /O..\downloads installer\slimehedron.iss || goto :fail
powershell -NoProfile -ExecutionPolicy Bypass -File installer\test-installer.ps1 || goto :fail
echo made downloads\Slimehedron-Setup.exe and downloads\Slimehedron-VST3.zip
exit /b 0

:fail
echo MAKE-ZIP FAILED
exit /b 1
