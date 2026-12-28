# 0024: the plugin's parts, its MIDI and its slime

Status: accepted (2026-12-28). Flah: "the most magical and fluid experience possible in the VST version ... ensure midi capabilities ... separate the
audio channels for multi output tracking in DAW". Web and FM-1 untouched.

**Decision.**
- **Five stereo outputs**, always there: Mix, Melody, Drums, Bass, Chords. Param 86 "outputs" (one mix / separate parts, default one mix) moves the parts onto
  theirs. Mix keeps the echo and the room. The parts skip the master's squeeze (one compressor cannot be shared by five tracks), wait as long as it does,
  and leave 3 dB under full scale.
- **MIDI three ways**: live out of the VST3 (it never left before: clap-wrapper 0.9.1 drops it), a MIDI file of the last eight bars dragged from a band slime,
  and in: held keys, pedal, bend, mod wheel. The file is rounded to the piano's keys; only live MPE / MTS-ESP carries scales between them.
- **clap-wrapper is patched as it is downloaded** (`vst/vst3/patch-wrapper.cmake`, seven holes, each with its reason). A new wrapper version that moved the code
  stops the build. Its one-step-too-many scale for menus stays: changing it would move every automation lane already drawn.
- **A touch while the DAW is stopped plays** the tank for 12 s (no band, no auto notes). It was silent, which read as broken.
- **The slime is drawn by the graphics card** (`ui/goo.js`): with a full tank the old window drew 30 frames a second on Flah's machine, this one 60. No card: the
  page's own painter, as before.
- **Subtraction budget.** In: four band slimes, "plays by itself", outputs, two MIDI buttons. Out: the five minis, the level meters, drums / band / auto
  notes chips, the slime button (vibes), the chord pill (vibes), the MIDI pill, the four-part hint line (now one hint at a time, gone once done).

**Not done.** A real drag into a real DAW is not machine-checked (the file and what a drop target reads are).

**Proof.** Core `studio::tests` (parts, held keys, bend, free play, loops), plugin `tests` / `take` / `drag`, `vst3/test-host.cpp` (the built VST3, as a DAW),
`dev-vstband`, `dev-vstlook`.
