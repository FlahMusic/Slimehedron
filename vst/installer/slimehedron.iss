; Slimehedron's installer (Inno Setup 6, the installer most Windows plugins ship with).
; It puts Slimehedron.vst3 in C:\Program Files\Common Files\VST3, where every DAW looks, and takes away the old
; milestone-1b test file (Slimehedron.clap). An uninstaller comes with it (Settings > Apps).
; Ticked by default: ODDSound's MTS-ESP library (0BSD, signed by ODDSound), which MIDI out's "MTS-ESP" tuning needs to
; retune other synths. It goes where ODDSound's own installer puts it, only when it is not there yet, and stays when
; Slimehedron is uninstalled (other synths use it too).
; Built by vst/make-installer.cmd from the release build in target\vst3\Release. Nobody runs this by hand.

#define AppVersion GetEnv("SLIME_VERSION")
#if AppVersion == ""
  #define AppVersion "0.3.0"
#endif

[Setup]
AppId={{6B0D7C2E-3F41-4C1B-9E58-5A7D1E2C9B13}
AppName=Slimehedron
AppVersion={#AppVersion}
AppPublisher=FlahMusic
AppPublisherURL=https://github.com/FlahMusic/Slimehedron
DefaultDirName={commoncf64}\VST3
DisableDirPage=yes
DisableProgramGroupPage=yes
Uninstallable=yes
UninstallDisplayName=Slimehedron (VST3)
PrivilegesRequired=admin
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\target\dist
OutputBaseFilename=Slimehedron-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Tasks]
Name: "mtsesp"; Description: "MTS-ESP, so synths on other tracks can play Slimehedron's exact microtonal pitches (ODDSound's free library)"

[Files]
Source: "..\target\vst3\Release\Slimehedron.vst3\*"; DestDir: "{commoncf64}\VST3\Slimehedron.vst3"; Flags: ignoreversion recursesubdirs createallsubdirs
; the GPL goes along quietly inside the plugin (no license page to click through: it's free software)
Source: "..\..\LICENSE"; DestDir: "{commoncf64}\VST3\Slimehedron.vst3\Contents\Resources"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "mts\LICENSE-MTS-ESP.txt"; DestDir: "{commoncf64}\VST3\Slimehedron.vst3\Contents\Resources"; Flags: ignoreversion
Source: "mts\LIBMTS.dll"; DestDir: "{commoncf64}\MTS-ESP"; Tasks: mtsesp; Flags: onlyifdoesntexist uninsneveruninstall

[InstallDelete]
; the old test build (milestone 1b) would show up as a second Slimehedron
Type: files; Name: "{commoncf64}\CLAP\Slimehedron.clap"
Type: files; Name: "{commoncf64}\CLAP\Slimehedron.clap.old"

[UninstallDelete]
Type: filesandordirs; Name: "{commoncf64}\VST3\Slimehedron.vst3"

[Messages]
FinishedLabel=Slimehedron is installed. In Studio One (or any DAW), rescan your plugins, put Slimehedron on an instrument track and press play.
