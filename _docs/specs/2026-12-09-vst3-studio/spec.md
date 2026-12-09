# The plugin is studio mode, as a VST3

Status: in-progress (2026-12-09)
Flah, 2026-12-09: "create the bones of the vst3 of slimehedron's studio mode in its entirety" ... "make the whole damn
thing we already made it, u know what its supposed to do and perform like from the website. so fucking finish it as a
vst3" ... "if u arent sure, look up how to make a vst3 imported from what we have so u dont make buggy messy shit".

## How (researched 2026-12-09)
Three ways to put an existing web audio app in a DAW:
1. The page in a webview, its WebAudio output captured into the plugin (BrowserInstrument, webVST). Rejected: the page's
   audio runs on the sound card's clock, not the DAW's (drift, dropouts), an offline bounce cannot work, the music stops
   when the window closes, and every note waits a WebAudio buffer.
2. The page's JS in an embedded JS engine with a native WebAudio (the `web-audio-api` crate). Rejected: index.html's
   engine is woven through the DOM, and the crate's render loop is private (no pull from a plugin's process call).
3. The engine in native code on the DAW's clock, the UI in a webview (JUCE 8's WebView UIs, nih-plug-webview with wry,
   Beamer): what ADR 0006 chose. Taken. Sound, tank and band in `slimehedron-core` (Rust), ported from index.html; the
   band's plan from the FM-1's C port (fm1/core/band.c, already note for note the site's: check-band.js). The window is
   WebView2 (wry, as a child of the host's window), drawing state the engine publishes; its controls send commands back.

## Done means
- One `Slimehedron.vst3`, loads in Studio One, plays with the transport: tempo, play/stop, bar position from the host.
- Studio's music, as the site makes it: the tank (shapes, solids, spin, goo, beat lock, auto-notes melody, walls that
  open/heal), the band (11 kits' drums with fills/grooves/humanize, bass, comp, pad), the chord brain (auto chords, a
  progression a person picks, the hand's chord from MIDI in), the key journey and slime mode, the step sequencer and
  drum grid, the mixer (levels, mute, solo), delay, reverb, tape warmth, limiter, the 0.891 ceiling.
- Parameters the DAW can automate; the whole state saved in the project and restored.
- MIDI in: notes play the melody voice and steer the chords. MIDI out: each part on its own channel.
- The window: the tank drawn live, studio's controls, all bound to the engine; closing it never stops the music.
- Checks: cargo tests per module, the VST3 test host (sound out on the host clock), Steinberg's validator 0 failed.

## Tracker (one line per part; Status in the line)
- [x] 00 WebAudio toolkit (core src/web): AudioParam automation, band-limited oscillators, the spec's biquads (dB-Q
  lowpass/highpass), Chromium's compressor with its makeup gain, 4x shaper, zero-latency FFT convolver, delay. 6 tests.
- [x] 01 engine (core src/studio): the conductor on the host clock (LOOK 60 ms ahead), buses and mixer, the duck, voice
  pools, play/stop/jump, position 0 resets to the seed. ~20 % of a core (examples/studio_bench).
- [x] 02 fx: ping-pong echo, the room (makeRoomIR, convolved), tape (dry path aligned to the oversampling), slime
  comp/EQ, limiter, the 0.891 ceiling. Latency reported (672 samples at 48 kHz).
- [x] 03 drums: every dHit piece per kit, KITTONE, PIECE_DB, KIT_DB, the hat choke; the seven feels and the performance
  pad; odd meters (the site's PATTERNS); each hit's exact strength (no clip at 127); the step grid (12 drums, 1/2/4 bars, per-step loudness
  and chance, played by the rhythm's drummer); triplets (the shuffle) and double/half time.
- [x] 04 band: band.c in Rust (identical to the C: band_golden.txt, 35k lines, sabotaged red), bass, pluck.
- [x] 05 harmony: auto chords, the 24 charts, the hand's chord from MIDI in, the key journey (+-7 in 52..64) and pinning.
- [~] 06 tank: on the clock, auto-notes on the band's chord, walls open/heal, MODS, the burst and the reform into a new
  shape, the solids and the orb (solidSub, the middle slice), the hands (strum, flick, tap, hold to loop), portal space (the
  site's two gliding wormholes, ported from fm1/core/tank.c; auto mixes it in with the slime), curved space (hypSub on the
  hyperboloid, hypCorner's tiling corners), the impossible shapes (impEdges, impSeam, penOut, two-sided bars,
  Shepard tones; in the reform pool). Left: their 3D surface drawings (the window draws the charts), curved solids; the goo spread over blocks is not needed (the tank is ~0.1 ms a tick).
- [x] 07 sequencer: SEQ (rows, direction, rate, notes/drums, arp, the four macros) on the conductor.
- [x] 08 plugin: transport, 71 params (ids fixed), state (text, bounded, garbage refused), MIDI in and out per part,
  latency, tail. 7 host-API tests.
- [x] 09 window: WebView2 (wry) child of the host's window; the tank live, every control, kit pictures, the triangle,
  the mixer slimes, the sequencer knobs, the drum grid, a keyboard; checked at 860/1180/1600 (nothing cut), opened in a
  real Win32 window (examples/gui_host) and through VST3's IPlugView (the test host).
- [x] 10 tests (core 112, plugin 7, VST3 host 26), Steinberg validator 537/0, README.
