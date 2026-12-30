@echo off
rem Slimehedron for the FM-1, the rebuilt version: double-click to open the installer page for slimehedron-fm1-NEW-WILD.fwsc (in this folder).
rem The page runs on this pc only. Use Chrome or Edge, a data USB cable, close other MIDI apps.
rem Close this window when the install is done.
echo Starting the installer page for slimehedron-fm1-NEW-WILD.fwsc ...
start "" cmd /c "timeout /t 6 >nul & start http://localhost:8767/install/"
wsl -e bash -lc "python3 '/mnt/c/flah plugins/plinky/fm1/app/install-page.py' '/mnt/c/flah plugins/plinky/downloads/FM-1/slimehedron-fm1-NEW-WILD.fwsc'"
pause
