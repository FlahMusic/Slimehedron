; Slimehedron's installer (Inno Setup 6). FOR THE AGENT: make-zip.cmd builds it, Flah only gets the .exe.
; It packs the very files the zip has (target\zip), into the places the zip's README names:
;   C:\Program Files\Common Files\VST3\Slimehedron.vst3   where every DAW looks
;   C:\Program Files\Common Files\MTS-ESP\LIBMTS.dll      ODDSound's library, only when it is not there yet; it stays
;                                                         when Slimehedron goes (other synths use it too)
; The uninstaller lives in C:\Program Files\Slimehedron and shows up in Settings > Apps.
; No license page to click through (Flah 2026-12-10); LICENSE.txt goes in with the plugin.
; /DTESTROOT=<folder> makes the test build (test-installer.ps1): the same script, into that folder, no admin, its own AppId.

#ifndef AppVersion
  #error make-zip.cmd passes /DAppVersion
#endif
#ifdef TESTROOT
  #define CF TESTROOT + "\Common Files"
  #define PF TESTROOT + "\Program Files"
  #define Guid "3C1E5A70-9D52-4E0B-8B7E-51113E7E57ED"
  #define Shown "Slimehedron installer test"
#else
  #define CF "{commoncf64}"
  #define PF "{commonpf64}"
  #define Guid "6B0D7C2E-3F41-4C1B-9E58-5A7D1E2C9B13"
  #define Shown "Slimehedron (VST3)"
#endif

[Setup]
AppId={{{#Guid}}
AppName=Slimehedron
AppVersion={#AppVersion}
AppPublisher=FlahMusic
AppCopyright=(c) 2026 FlahMusic. All rights reserved.
VersionInfoVersion={#AppVersion}
DefaultDirName={#PF}\Slimehedron
; the December installer kept its uninstaller in the VST3 folder itself: don't follow it there
UsePreviousAppDir=no
DisableDirPage=yes
DisableProgramGroupPage=yes
UninstallDisplayName={#Shown}
UninstallDisplayIcon={app}\slimehedron.ico
SetupIconFile=slimehedron.ico
#ifdef TESTROOT
PrivilegesRequired=lowest
#else
PrivilegesRequired=admin
#endif
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
; never closes someone's DAW: PrepareToInstall asks them to
CloseApplications=no
OutputBaseFilename=Slimehedron-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Files]
Source: "..\target\zip\VST3\Slimehedron.vst3\*"; DestDir: "{#CF}\VST3\Slimehedron.vst3"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\target\zip\MTS-ESP\LIBMTS.dll"; DestDir: "{#CF}\MTS-ESP"; Flags: onlyifdoesntexist uninsneveruninstall
Source: "..\target\zip\MTS-ESP\LICENSE-MTS-ESP.txt"; DestDir: "{#CF}\MTS-ESP"; Flags: onlyifdoesntexist uninsneveruninstall
Source: "slimehedron.ico"; DestDir: "{app}"; Flags: ignoreversion

[InstallDelete]
; the old test build would show up as a second Slimehedron
Type: files; Name: "{#CF}\CLAP\Slimehedron.clap"

[UninstallDelete]
Type: filesandordirs; Name: "{#CF}\VST3\Slimehedron.vst3"

[Messages]
ReadyLabel1=Slimehedron is ready to install.
ReadyLabel2b=Close your music program first, then click Install.
FinishedLabelNoIcons=Slimehedron is installed.%n%nOpen your music program, rescan plugins, and put Slimehedron on an instrument track. Press play.

[Code]
const Busy = 'Slimehedron is open in your music program. Close that program, then try again.';

var OldUninstaller: String;

{ a plugin a DAW has loaded can't be opened for writing }
function PluginInUse(): Boolean;
var F: TFileStream; P: String;
begin
  Result := False;
  P := ExpandConstant('{#CF}\VST3\Slimehedron.vst3\Contents\x86_64-win\Slimehedron.vst3');
  if not FileExists(P) then Exit;
  try
    F := TFileStream.Create(P, fmOpenReadWrite);
    F.Free;
  except
    Result := True;
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := '';
  if PluginInUse() then begin Result := Busy; Exit; end;
  RegQueryStringValue(HKA, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{' + '{#Guid}' + '}_is1', 'UninstallString', OldUninstaller);
  OldUninstaller := RemoveQuotes(OldUninstaller);
end;

{ the December installer's own uninstaller, only the file Windows had on record as Slimehedron's: this one replaces it }
procedure CurStepChanged(CurStep: TSetupStep);
begin
  if (CurStep = ssPostInstall) and (OldUninstaller <> '') and (CompareText(ExtractFileDir(OldUninstaller), ExpandConstant('{#CF}\VST3')) = 0) then begin
    DeleteFile(OldUninstaller);
    DeleteFile(ChangeFileExt(OldUninstaller, '.dat'));
    DeleteFile(ChangeFileExt(OldUninstaller, '.msg'));
  end;
end;

function InitializeUninstall(): Boolean;
begin
  Result := not PluginInUse();
  if not Result then SuppressibleMsgBox(Busy, mbError, MB_OK, IDOK);
end;
