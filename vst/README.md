# Slimehedron plugin

Slimehedron's **studio** as a **VST3** instrument for Windows (ADR 0015). Put it on an instrument track, press play in
your DAW: the slime tank, the band (drums, bass, chords) and the sequencer play on your DAW's tempo, with its window
showing the tank live. Spec and tracker: `_docs/specs/2026-12-09-vst3-studio/spec.md`.

## Install

- **Installer:** https://flahmusic.github.io/Slimehedron/downloads/Slimehedron-Setup.exe (run it; it puts the plugin in
  `C:\Program Files\Common Files\VST3`, takes away the old test build, adds an uninstaller, and, ticked by default,
  ODDSound's MTS-ESP library for microtonal MIDI out). It is not code-signed, so the first time Windows says "Windows
  protected your PC": **More info**, **Run anyway**.
- **Or by hand:** https://flahmusic.github.io/Slimehedron/downloads/Slimehedron-VST3.zip, unzip it and drop the
  `Slimehedron.vst3` folder into `C:\Program Files\Common Files\VST3`.

Then in Studio One: rescan plugins, put **Slimehedron** (FlahMusic, VST3 instruments) on an instrument track, press play.

## Building a release (the agent's job)

`vst\make-installer.cmd`: builds `Slimehedron.vst3` (Rust, CMake, Visual Studio's C++ tools; the first run fetches
Steinberg's VST3 SDK and clap-wrapper, both MIT), loads it like a DAW does (`slimehedron-vst3-test`: sound, pitch,
latency, the band on the host's clock, the window), then makes `downloads\Slimehedron-Setup.exe` (Inno Setup 6, script
`installer\slimehedron.iss`) and `downloads\Slimehedron-VST3.zip`, which the site publishes.

The window needs Microsoft Edge WebView2, which every Windows 10/11 has. Its files live in
`%LOCALAPPDATA%\Slimehedron\WebView2`.

## What it does

- **On your DAW's clock**: tempo, play/stop, the song position, the loop, and the DAW's own bar lines (bar 1 of the
  band is the DAW's bar 1, and after a time signature change mid-song the bars start where the DAW's do). Any time
  signature a DAW can set: 4/4 and 2/2 with the full band; the site's 3/4 waltz, 6/8, 5/4, 7/8 and 9/8 note for note;
  every other meter (2/4, 7/4, 5/8, 11/8, 12/8, ...) with a skeleton built from its groups of twos and threes. The
  **meter** control can pick one over the DAW's (bars then count from the song's start). Stop and the notes ring out;
  play from bar 1 and the same song plays the same way again (the random seed resets).
- **The tank**: walls that are notes, balls that bounce in time (beat lock, the quantize grid), the auto-notes melody,
  the goo that fills it, walls that open every 8 bars and heal every 24, a burst when it brims (or every 128 bars with the
  slime on) and a new shape after; flat shapes of 3 to 12 walls or a solid (tetrahedron, cube, octahedron, dodecahedron,
  icosahedron, the orb with a face for every note) or an impossible shape (the Mobius strip, the Klein bottle, the torus:
  their sides glued, the Klein's and torus's notes floating bars; the Penrose stairs climbing for ever in Shepard tones); normal, portal (two wormholes glide round the walls and carry balls
  through) or curved space (the hyperbolic plane: the walls are its straight lines, the balls shrink toward the rim; a
  solid in curved space lives in the hyperbolic ball, its faces bent); on auto the slime brings portal or curved in on
  about one new shape in three (a solid: curved or normal). In the window: tap to drop a note, drag from the edge to strum the
  walls, flick inside to spin the shape, hold a spot to plant a seed that rings it once a bar (up to 6; tap it to remove).
- **The band** (the site's, note for note: `band_golden.txt`): 11 rhythms with fills, ghost notes and the human feel,
  the seven feels (human, straight, swing, shuffle, backbeat, late, early), triplets (the 12/8 shuffle), double or half
  time, the performance pad (simple..busy,
  soft..loud), a bass player and a keyboard player, auto chords, the 24 chord charts, the key journey (about every
  90 s with the slime on; a key picked by hand stays), and your own drum grid (the site's step grid: 12 drums, 1, 2 or
  4 bars, each step's loudness and chance, played by the rhythm's drummer with its feel; start it from the rhythm).
- **The sound**: the site's synth voice (wave, sub, ADSR, filter, envelope), its drums piece by piece, the bass, the
  plucks; the mix the site measured (the kick ducks the band, the drum glue, the presence dip, per-kit trims), the
  ping-pong echo, the room, the tape warmth, the slime's compressor, the limiter and the 0.891 ceiling.
- **The step sequencer**: two rows of 8, forward / reverse / bounce / random, 16ths / 8ths / quarters, notes or drums,
  arpeggio, chance, humanize, wander, repeat.
- **Parameters**: 74 controls the DAW can automate (ids fixed; see `slimehedron-plugin/src/params.rs`). The song is saved
  in your project (`state`: text, every value range-checked).
- **MIDI in**: your keys play the melody voice at once (never quantized) and your chords steer the band's chords.
  **MIDI out**: every part on its own channel (1 melody, 2 drums, 3 bass, 4 chords) to record or re-voice, with the
  notes' exact pitches three ways (**MIDI tuning**): *rounded* (the nearest key), *MPE* (each note its own channel 2..15
  and a pitch bend, +-48 semitones by default: 0.59 cents a step; the zone is sent at every start; drums on 16) or
  *MTS-ESP* (plain notes; Slimehedron becomes the MTS-ESP tuning master and retunes each key it sends in every
  listening synth: Surge XT, Vital, Pigments, u-he, ...; the installer adds ODDSound's free library).
- **Latency**: reported to the DAW (the site's own look-ahead: two compressors and the ceiling's oversampling, ~14 ms),
  so the DAW lines the plugin up with the grid.
- **Light on the CPU**: about 5 % of one core while it plays (this laptop; it was 20 %), and nothing while the DAW is
  stopped and the tail has rung out (it sleeps and tells the host its output is silent).
- **The window** (1440 x 900, resizable): song and band on the left, the tank in the middle, the rest in tabs (sound,
  tank, mix, steps, drum grid, MIDI); the tank redrawn at the screen's rate from 60 pictures a second. The impossible
  shapes show as their real turning surfaces (the Mobius strip, the Klein bottle, the torus) and the Penrose stairs as
  Penrose drew them (four flights of blocks in isometric view, closing on paper), or as their flat charts.
  It opens in about half a second.

Not yet: a solid in portal space (the site puts its wormholes on a solid's faces; here a solid has no portals).

## How it is put together

- `slimehedron-core`: the engine, no dependencies. `web/` is WebAudio as arithmetic (AudioParam automation, the spec's
  biquads, band-limited oscillators, Chromium's compressor, an oversampled shaper, an FFT convolver); `band/` is the
  band (a port of `fm1/core/band.c`, checked line for line against the C); `studio/` is the engine (the conductor, the
  instruments, the mix); `tank/` the tank.
- `slimehedron-plugin`: the plugin (CLAP inside, made a VST3 by clap-wrapper), its parameters, state, MIDI, and the
  window (`gui.rs` + `ui/index.html`, WebView2 through wry; the site's art served from the repo's own files).
- `vst3/`: the VST3 build (CMake) and its test host.

## Tests

    cargo test --release

The core's tests render audio and measure it (pitches, timing, the band against the C, every drum piece, the mix
staying under the ceiling, stop, the same song twice, the burst). The plugin's tests drive it through the entry point a
host uses (MPE out, the DAW's bar lines through a meter change). The MTS-ESP test loads ODDSound's library, so it runs
only when asked: `cargo test --release -p slimehedron-plugin -- --ignored mts_esp`. `make-installer.cmd` runs the VST3
test host. Steinberg's validator (537 / 0 on 2026-12-10):

    target\vst3sdk-tools\bin\Release\validator.exe -e target\vst3\Release\Slimehedron.vst3

(build it once: see the git history of this file, 98a0c87, for the four commands). Benchmarks:
`cargo run --release -p slimehedron-core --example studio_bench` (about 20 % of one core). To look at the window without
a DAW: `cargo run --release -p slimehedron-plugin --example gui_host -- out.bmp 8`.
