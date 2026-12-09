@echo off
rem Copies the built Slimehedron.vst3 into Windows' VST3 folder, where Studio One looks. Run build-vst3.cmd first.
rem Right-click -> "Run as administrator" (Program Files needs it). It also moves an old Slimehedron.clap out of the
rem CLAP folder (to Slimehedron.clap.old), so Studio One lists one Slimehedron, the VST3 (ADR 0015).
setlocal
cd /d "%~dp0"
rem An optional first argument replaces "C:\Program Files\Common Files" (for testing the script).
set "ROOT=%CommonProgramFiles%"
if not "%~1"=="" set "ROOT=%~1"
set SRC=target\vst3\Release\Slimehedron.vst3
set "DST=%ROOT%\VST3\Slimehedron.vst3"

if not exist "%SRC%\Contents\x86_64-win\Slimehedron.vst3" (
  echo No build yet. Run build-vst3.cmd first.
  pause
  exit /b 1
)
if not exist "%ROOT%\VST3" mkdir "%ROOT%\VST3" || goto :fail
if exist "%DST%" rmdir /s /q "%DST%" || goto :fail
xcopy /e /i /q /y "%SRC%" "%DST%" >nul || goto :fail
if exist "%ROOT%\CLAP\Slimehedron.clap" move /y "%ROOT%\CLAP\Slimehedron.clap" "%ROOT%\CLAP\Slimehedron.clap.old" >nul

echo Installed: %DST%
echo In Studio One: rescan plugins if it is not in the browser yet, then put Slimehedron on an instrument track.
pause
exit /b 0

:fail
echo.
echo Could not copy. Right-click install-vst3.cmd and pick "Run as administrator".
pause
exit /b 1
