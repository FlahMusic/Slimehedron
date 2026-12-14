SLIMEHEDRON (VST3 instrument for Windows)
=========================================

Install (one drag):

  1. Open C:\Program Files\Common Files in File Explorer.
  2. Drag the VST3 folder and the MTS-ESP folder from this zip into it.
     Windows asks for admin permission and whether to merge the folders: say yes.

  That puts:
    VST3\Slimehedron.vst3   ->  C:\Program Files\Common Files\VST3\Slimehedron.vst3
    MTS-ESP\LIBMTS.dll      ->  C:\Program Files\Common Files\MTS-ESP\LIBMTS.dll

  If Windows says LIBMTS.dll is already there, skip it: another synth installed it.
  MTS-ESP is only needed for "MIDI tuning: MTS-ESP" (retuning other synths). Leave it out if you never use that.

Then in your DAW (Studio One, Ableton, Reaper, ...): rescan plugins, put Slimehedron (FlahMusic) on an
instrument track, press play.

Updating: drag the new VST3 folder in the same way and replace the old files. Close the DAW first.
Removing: delete C:\Program Files\Common Files\VST3\Slimehedron.vst3.
Old test build: if C:\Program Files\Common Files\CLAP\Slimehedron.clap is there, delete it (it shows up twice).
Had the old Setup.exe version? Remove it in Settings > Apps first (Slimehedron (VST3)), then drag this one in.

Free software (GPL-3.0, LICENSE.txt inside Slimehedron.vst3\Contents\Resources).
MTS-ESP is ODDSound's library (0BSD, LICENSE-MTS-ESP.txt). Source: https://github.com/FlahMusic/Slimehedron
