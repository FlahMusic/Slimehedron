SLIMEHEDRON (VST3 instrument for Windows)
=========================================

The easy way: Slimehedron-Setup.exe, from the same place as this zip, does all of this for you, and shows
which folder it goes in (you can change it).

Install by hand (one drag):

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

What the buttons do: tap a mood, tap inside the shape, drag the big slime. That's it. "advanced" (top right) shows every control.

Each part on its own track (mix the drums, bass, chords and melody by themselves):
  1. In Slimehedron: advanced > DAW > outputs > separate parts.
  2. In your DAW, switch on the plugin's extra outputs. They are called Melody, Drums, Bass and Chords.
       Studio One: open the Console, find Slimehedron in the instrument list on its left, and tick the outputs
       Ableton:    make an audio track for each part, "Audio From" = the Slimehedron track, pick the part under it, Monitor = In
       Reaper:     when you add Slimehedron it asks to build the routing: say yes
       FL Studio:  the plugin window's gear > Processing > "Auto map outputs"
  The first output (Mix) keeps the echo and the room for all of them.

MIDI:
  - Drag a band slime (melody, drums, bass, chords) onto a track: the last 8 bars it played, as a MIDI clip.
    advanced > DAW has one for the whole band. If your DAW won't take the drag, "show the file" opens its folder.
  - Or record it live: a MIDI track that takes its input from Slimehedron. Melody is channel 1, drums 2, bass 3, chords 4.
  - Your keyboard plays it too: held notes, sustain pedal, pitch bend and mod wheel all work.

Updating: drag the new VST3 folder in the same way and replace the old files. Close the DAW first.
Removing: Settings > Apps > Slimehedron (VST3) if you used the Setup.exe (MTS-ESP stays: other synths may use it). By hand: delete C:\Program Files\Common Files\VST3\Slimehedron.vst3.
Old test build: if C:\Program Files\Common Files\CLAP\Slimehedron.clap is there, delete it (it shows up twice).

(c) 2026 FlahMusic. All rights reserved. Free to use; the music you make with it is yours.
The full terms and the list of other people's parts are inside Slimehedron.vst3\Contents\Resources
(LICENSE.txt, THIRD-PARTY-NOTICES.txt). MTS-ESP is ODDSound's library (LICENSE-MTS-ESP.txt).
