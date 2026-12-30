# Does the installer do what it says? Builds slimehedron.iss into a folder of its own (no admin, nothing real touched) and
# runs it there with no window: over the December installer's leftovers, with a DAW open, clean, and out again.
$ErrorActionPreference='Stop'
$vst=Split-Path $PSScriptRoot; $rel="$vst\target\vst3\Release"; $zip="$vst\target\zip"
$T="$env:TEMP\slimehedron-installer-test"; if(Test-Path $T){Remove-Item $T -Recurse -Force}; New-Item -ItemType Directory $T | Out-Null
$iscc="$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"; if(!(Test-Path $iscc)){$iscc="${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"}
$key='HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{3C1E5A70-9D52-4E0B-8B7E-51113E7E57ED}_is1'
$script:bad=0; function Check($c,$t){ if($c){"  PASS  $t"}else{"  FAIL  $t";$script:bad++} }
function Run($exe){ (Start-Process $exe -ArgumentList '/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART' -Wait -PassThru -WindowStyle Hidden).ExitCode }
$cf="$T\Common Files"; $pl="$cf\VST3\Slimehedron.vst3"; $dll="$pl\Contents\x86_64-win\Slimehedron.vst3"
try {
  & $iscc /Q /DAppVersion=0.0.1 "/DTESTROOT=$T" "/O$T" "$PSScriptRoot\slimehedron.iss"; if($LASTEXITCODE){throw 'the test build failed'}
  $setup="$T\Slimehedron-Setup.exe"
  # what December's installer left: an old plugin, its uninstaller in the VST3 folder, the CLAP; and things that are not ours
  New-Item -ItemType Directory -Force (Split-Path $dll),"$cf\CLAP","$cf\MTS-ESP" | Out-Null
  'old' | Set-Content $dll; 'x' | Set-Content "$cf\CLAP\Slimehedron.clap"; 'theirs' | Set-Content "$cf\MTS-ESP\LIBMTS.dll"; 'theirs' | Set-Content "$cf\VST3\Other.vst3"
  'exe','dat' | ForEach-Object { 'old' | Set-Content "$cf\VST3\unins000.$_"; 'theirs' | Set-Content "$cf\VST3\unins001.$_" }
  New-Item -Force $key | Out-Null; Set-ItemProperty $key UninstallString "`"$cf\VST3\unins000.exe`""

  $hold=[IO.File]::Open($dll,'Open','Read','Read'); $code=Run $setup; $hold.Close()
  Check ($code -eq 7 -and (Get-Content $dll) -eq 'old') "plugin open in a DAW: it says so before it starts, and changes nothing (exit $code, want 7)"

  $code=Run $setup; Check ($code -eq 0) "installs over the old one (exit $code)"
  $want=Get-ChildItem "$zip\VST3" -Recurse -File; $diff=@($want | Where-Object { $o=$_.FullName.Replace("$zip\VST3","$cf\VST3"); !(Test-Path $o) -or (Get-FileHash $o).Hash -ne (Get-FileHash $_.FullName).Hash })
  Check ($want.Count -ge 4 -and !$diff) "all $($want.Count) files are the zip's, byte for byte"
  Check ((Get-Content "$pl\Contents\Resources\LICENSE.txt" -Raw) -match 'All rights reserved') 'the all rights reserved license is in it'
  Check (!(Test-Path "$cf\CLAP\Slimehedron.clap") -and !(Test-Path "$cf\VST3\unins000.*")) "the old test build and the old uninstaller are gone"
  Check ((Get-Content "$cf\MTS-ESP\LIBMTS.dll") -eq 'theirs' -and (Test-Path "$cf\VST3\Other.vst3") -and (Test-Path "$cf\VST3\unins001.exe")) "other people's files are untouched"
  $un=(Get-ItemProperty $key).UninstallString.Trim('"'); Check ($un -like "$T\Program Files\Slimehedron\unins*.exe" -and (Test-Path $un)) 'Settings > Apps points at the new uninstaller'
  $null=& "$rel\slimehedron-vst3-test.exe" $pl; Check ($LASTEXITCODE -eq 0) 'the installed plugin loads and plays in the test host'

  $hold=[IO.File]::Open($dll,'Open','Read','Read'); $null=Run $un; $hold.Close(); Check (Test-Path $dll) 'uninstall with a DAW open: it stops'
  $code=Run $un; for($i=0;$i -lt 40 -and (Test-Path "$T\Program Files\Slimehedron");$i++){Start-Sleep -Milliseconds 250}
  Check ($code -eq 0 -and !(Test-Path $pl) -and !(Test-Path "$T\Program Files\Slimehedron") -and !(Test-Path $key)) 'uninstall takes out the plugin, its folder and the Settings entry'
  Check ((Test-Path "$cf\VST3\Other.vst3") -and (Test-Path "$cf\MTS-ESP\LIBMTS.dll")) "and leaves other people's files"

  Remove-Item $cf -Recurse -Force; $code=Run $setup
  Check ($code -eq 0 -and (Test-Path $dll) -and (Get-FileHash "$cf\MTS-ESP\LIBMTS.dll").Hash -eq (Get-FileHash "$zip\MTS-ESP\LIBMTS.dll").Hash) 'a pc that never had it: plugin and MTS-ESP go in'
  $null=Run ((Get-ItemProperty $key).UninstallString.Trim('"')); Check (!(Test-Path $pl)) 'and out again'

  # and by hand: every page seen and clicked, on a desktop of its own (Flah 2026-12-30: "it has two insall pages")
  function Walk { & powershell -NoProfile -ExecutionPolicy Bypass -File "$PSScriptRoot\walk.ps1" $setup "$T\walk" @args }
  $w=@(Walk); $pages=@($w | Where-Object { $_ -match '^page.*\[' }); $w | ForEach-Object { "        $_" }
  Check ($pages.Count -eq 2 -and $pages[0] -like "*Read the terms*$cf\VST3*``[Change``] ``[Install``]*" -and $pages[1] -like '*Done!*`[Close`]*' -and $w[-1] -eq 'exit 0' -and (Test-Path $dll)) 'clicked through: it shows the folder, one Install, one Close, and it is in'
  # the folder: typed by hand, the next install remembers it, there is never a second copy; half a path is refused
  $two="$T\My Plugins"; $dll2="$two\Slimehedron.vst3\Contents\x86_64-win\Slimehedron.vst3"
  $w=@(Walk -Folder $two); Check ($w[-1] -eq 'exit 0' -and ($w -join ' ') -like '*Not the usual folder*' -and (Test-Path $dll2) -and !(Test-Path $pl)) 'another folder: it goes there, and the copy in the old folder is gone'
  $null=Run $setup; Check ((Test-Path $dll2) -and !(Test-Path $pl)) 'the next update goes to the same folder'
  $hold=[IO.File]::Open($dll2,'Open','Read','Read'); $null=Run ((Get-ItemProperty $key).UninstallString.Trim('"')); $hold.Close(); Check (Test-Path $dll2) 'uninstall there with a DAW open: it stops'
  $null=Run ((Get-ItemProperty $key).UninstallString.Trim('"')); Check (!(Test-Path "$two\Slimehedron.vst3")) 'uninstall finds it there too'
  $w=@(Walk -Folder 'plugins' -Max 2); Check (($w -join ' ') -like '*needs its whole path*' -and !(Test-Path $pl)) 'half a path: it says so and installs nothing'
  $null=Run $setup
  $w=@(Walk -Lock $dll); $pages=@($w | Where-Object { $_ -match '^page.*\[' }); $w | ForEach-Object { "        $_" }
  Check ($pages.Count -eq 3 -and $pages[1] -like '*is open in your music program*`[Install`]*' -and $pages[2] -like '*Done!*' -and $w[-1] -eq 'exit 0') 'open in a DAW: it says so on the same page, and Install works once the DAW is closed'
  $null=Run ((Get-ItemProperty $key).UninstallString.Trim('"')); Check (!(Test-Path $pl)) 'and out again'
} finally { Start-Sleep 1; if(Test-Path $key){Remove-Item $key -Recurse -Force}; Remove-Item $T -Recurse -Force -ErrorAction SilentlyContinue }
if($script:bad){"$($script:bad) FAILURE(S)";exit 1}; 'the installer works'; exit 0
