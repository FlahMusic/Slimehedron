; Slimehedron's installer (Inno Setup 6). FOR THE AGENT: make-zip.cmd builds it, Flah only gets the .exe.
; It packs the very files the zip has (target\zip), into the places the zip's README names, all of them shown in the window:
;   C:\Program Files\Common Files\VST3\Slimehedron.vst3   where every DAW looks; another folder can be typed or picked
;                                                         (or given: /VST3DIR="D:\plugins")
;   C:\Program Files\Common Files\MTS-ESP\LIBMTS.dll      ODDSound's library, only when it is not there yet; it stays
;                                                         when Slimehedron goes (other synths use it too)
; The uninstaller lives in C:\Program Files\Slimehedron and shows up in Settings > Apps.
; One window (Flah 2026-12-30: "the exe is half ass, it has two insall pages"): one picture (window.png, painted by
; window.py), one button. Install, a bar in the same place, done. The terms are a line with a link, not a page.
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
DisableWelcomePage=no
DisableReadyPage=yes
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
Source: "..\target\zip\VST3\Slimehedron.vst3\*"; DestDir: "{code:Vst3Dir}\Slimehedron.vst3"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\target\zip\MTS-ESP\LIBMTS.dll"; DestDir: "{#CF}\MTS-ESP"; Flags: onlyifdoesntexist uninsneveruninstall
Source: "..\target\zip\MTS-ESP\LICENSE-MTS-ESP.txt"; DestDir: "{#CF}\MTS-ESP"; Flags: onlyifdoesntexist uninsneveruninstall
Source: "slimehedron.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "window.png"; Flags: dontcopy
Source: "..\..\LICENSE.txt"; Flags: dontcopy

[InstallDelete]
; the old test build would show up as a second Slimehedron
Type: files; Name: "{#CF}\CLAP\Slimehedron.clap"

[UninstallDelete]
Type: filesandordirs; Name: "{code:Vst3Dir}\Slimehedron.vst3"

[Code]
const Busy = 'Slimehedron is open in your music program. Close that program, then try again.';

var OldUninstaller: String; Say, Terms, Also: TNewStaticText; Where: TNewEdit; Pick: TNewButton;

function UsualDir(): String; begin Result := ExpandConstant('{#CF}\VST3'); end;

{ the VST3 folder: the one in the window }
function Vst3Dir(Param: String): String;
begin
  Result := RemoveBackslashUnlessRoot(Trim(Where.Text));
end;

{ where the last install put it: the December installer didn't write that down, it only knew the usual place }
function DirBefore(): String;
begin
  Result := GetPreviousData('Vst3Dir', '');
  if (Result = '') and (OldUninstaller <> '') then Result := UsualDir();
end;

procedure RegisterPreviousData(PreviousDataKey: Integer);
begin
  SetPreviousData(PreviousDataKey, 'Vst3Dir', Vst3Dir(''));
end;

{ a plugin a DAW has loaded can't be opened for writing }
function InUse(Dir: String): Boolean;
var F: TFileStream; P: String;
begin
  Result := False;
  P := Dir + '\Slimehedron.vst3\Contents\x86_64-win\Slimehedron.vst3';
  if (Dir = '') or not FileExists(P) then Exit;
  try
    F := TFileStream.Create(P, fmOpenReadWrite);
    F.Free;
  except
    Result := True;
  end;
end;

{ what stands in the way of installing now, in words; empty when nothing does }
function Trouble(): String;
var D: String;
begin
  Result := '';
  D := Vst3Dir('');
  if (Length(D) < 3) or ((Copy(D, 2, 2) <> ':\') and (Copy(D, 1, 2) <> '\\')) then Result := 'That folder needs its whole path, like C:\plugins\VST3.'
  else if InUse(D) or InUse(DirBefore()) then Result := Busy;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := Trouble();
end;

{ one Slimehedron, not two: the copy in the folder it was in before goes when the folder has changed. And the December
  installer's own uninstaller, only the file Windows had on record as Slimehedron's: this one replaces it }
procedure CurStepChanged(CurStep: TSetupStep);
var Old: String;
begin
  if CurStep = ssInstall then begin
    Old := DirBefore();
    if (Old <> '') and (CompareText(Old, Vst3Dir('')) <> 0) then DelTree(Old + '\Slimehedron.vst3', True, True, True);
  end;
  if (CurStep = ssPostInstall) and (OldUninstaller <> '') and (CompareText(ExtractFileDir(OldUninstaller), UsualDir()) = 0) then begin
    DeleteFile(OldUninstaller);
    DeleteFile(ChangeFileExt(OldUninstaller, '.dat'));
    DeleteFile(ChangeFileExt(OldUninstaller, '.msg'));
  end;
end;

function InitializeUninstall(): Boolean;
begin
  Result := not InUse(GetPreviousData('Vst3Dir', ''));
  if not Result then SuppressibleMsgBox(Busy, mbError, MB_OK, IDOK);
end;

procedure ShowTerms(Sender: TObject);
var T: AnsiString;
begin
  ExtractTemporaryFile('LICENSE.txt');
  if LoadStringFromFile(ExpandConstant('{tmp}\LICENSE.txt'), T) then MsgBox(String(T), mbInformation, MB_OK);
end;

{ window.png is 1200 x 860: a place on it, in the window's pixels }
function PX(V: Integer): Integer; begin Result := V * WizardForm.ClientWidth div 1200; end;
function PY(V: Integer): Integer; begin Result := V * WizardForm.ClientHeight div 860; end;

function Words(T: String; Top, Tall, Size: Integer): TNewStaticText;
begin
  Result := TNewStaticText.Create(WizardForm);
  Result.Parent := WizardForm;
  Result.AutoSize := False;
  Result.WordWrap := True;
  Result.Color := clWhite;
  Result.Font.Name := 'Segoe UI';
  Result.Font.Size := Size;
  Result.Font.Color := $53462A;
  Result.SetBounds(PX(510), PY(Top), PX(610), PY(Tall));
  Result.Caption := T;
end;

procedure WhereChanged(Sender: TObject);
begin
  if CompareText(Vst3Dir(''), UsualDir()) = 0 then Also.Caption := 'That is where every music program looks.' else Also.Caption := 'Not the usual folder: tell your music program to look there.';
  Also.Caption := Also.Caption + #13#10 + 'Also on your PC:' + #13#10 + ExpandConstant('{#CF}\MTS-ESP') + '  (shared tuning file)' + #13#10 + ExpandConstant('{#PF}\Slimehedron') + '  (the uninstaller)';
end;

procedure PickClick(Sender: TObject);
var D: String;
begin
  D := Vst3Dir('');
  if BrowseForFolder('Which folder should Slimehedron.vst3 go in?', D, True) then Where.Text := D;
end;

procedure InitializeWizard();
var Pic: TBitmapImage;
begin
  RegQueryStringValue(HKA, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{' + '{#Guid}' + '}_is1', 'UninstallString', OldUninstaller);
  OldUninstaller := RemoveQuotes(OldUninstaller);
  WizardForm.OuterNotebook.Hide;
  WizardForm.Bevel.Hide;
  WizardForm.ClientHeight := WizardForm.ClientWidth * 860 div 1200;
  Pic := TBitmapImage.Create(WizardForm);
  Pic.Parent := WizardForm;
  Pic.Stretch := True;
  Pic.SetBounds(0, 0, WizardForm.ClientWidth, WizardForm.ClientHeight);
  ExtractTemporaryFile('window.png');
  Pic.PngImage.LoadFromFile(ExpandConstant('{tmp}\window.png'));
  Say := Words('', 180, 240, 11);
  Where := TNewEdit.Create(WizardForm);
  Where.Parent := WizardForm;
  Where.Font.Name := 'Segoe UI';
  Where.SetBounds(PX(510), PY(298), PX(470), PY(50));
  Where.OnChange := @WhereChanged;
  Pick := TNewButton.Create(WizardForm);
  Pick.Parent := WizardForm;
  Pick.Caption := 'Change';
  Pick.SetBounds(PX(990), PY(294), PX(130), PY(54));
  Pick.OnClick := @PickClick;
  Also := Words('', 358, 150, 8);
  Terms := Words('Free to use, all rights reserved. Read the terms', 622, 40, 8);
  Terms.Cursor := crHand;
  Terms.OnClick := @ShowTerms;
  WizardForm.ProgressGauge.Parent := WizardForm;
  WizardForm.ProgressGauge.SetBounds(PX(510), PY(530), PX(610), PY(30));
  WizardForm.ProgressGauge.Hide;
  Where.Text := ExpandConstant('{param:VST3DIR|' + GetPreviousData('Vst3Dir', UsualDir()) + '}');
  WhereChanged(nil);
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  WizardForm.Caption := 'Slimehedron {#AppVersion}';
  WizardForm.CancelButton.Hide;
  WizardForm.BackButton.Hide;
  WizardForm.NextButton.SetBounds(PX(510), PY(520), PX(610), PY(88));
  WizardForm.NextButton.Font.Size := 12;
  WizardForm.ProgressGauge.Visible := CurPageID = wpInstalling;
  Terms.Visible := CurPageID = wpWelcome;
  Where.Visible := Terms.Visible;
  Pick.Visible := Terms.Visible;
  Also.Visible := Terms.Visible;
  if CurPageID = wpWelcome then Say.Height := PY(110) else Say.Height := PY(320);
  case CurPageID of
    wpWelcome: begin Say.Caption := 'Close your music program, then hit install.' + #13#10 + 'It goes in this folder:'; WizardForm.NextButton.Caption := 'Install'; end;
    wpInstalling: Say.Caption := 'Pouring the slime...';
    wpPreparing: Say.Caption := Trouble();
    wpFinished: begin Say.Caption := 'Done!' + #13#10#13#10 + 'Open your music program, rescan plugins, put Slimehedron on an instrument track and press play.' + #13#10#13#10 + 'It is in ' + Vst3Dir(''); WizardForm.NextButton.Caption := 'Close'; end;
  end;
end;

{ something in the way: say so right here, and Install stays there to try again }
function NextButtonClick(CurPageID: Integer): Boolean;
var T: String;
begin
  Result := True;
  if (CurPageID <> wpWelcome) or WizardSilent then Exit;
  T := Trouble();
  Result := T = '';
  if not Result then Say.Caption := T;
end;
