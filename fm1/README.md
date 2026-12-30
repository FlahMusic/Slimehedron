# Slimehedron on the M-VAVE FM-1 (custom firmware, in progress)

**Two firmwares live here.** `app/` is the rebuilt one (2026-12-29): our own sound, screen and panel code on fm1-base
(MPL-2.0), read from `C:\flah plugins\FM1 LYRA\vendor\fm1-base`, never edited there. All new work goes there.
`firmware/` is the older one on SLOOP (GPL-3.0-only): frozen, kept until `app/` has been tried on a real FM-1; paste
nothing from it that came from SLOOP. Both share `core/`.

- Build (WSL): `sh fm1/app/build.sh [wild] [host] [ship]`; `ship` makes the release (`app/VERSION`) and puts it in `downloads/FM-1`.
- Check: `sh fm1/app/tests/all.sh [names]` runs the device checks side by side in fm1-emu's strict mode and prints a
  summary (needs a build and `tests/build-bench.sh`). Loudness: `tests/levels.sh`, `tests/trim.py`.
- Install page: `app/install-page.py` (the .bat files in `downloads/FM-1` run it).

Below: the shared core, then the older firmware.

Its own branch of files: nothing here edits `index.html`, `tank3d.js` or `vst/`, and nothing there edits this.
Plan and open questions: `_docs/specs/2026-11-03-fm1-firmware/brief.md`, `_docs/specs/2026-11-06-many-walls/`.

- `core/`: portable C99, no malloc. `solid.c` is the web's solid maths (cube ... orbs, cut / flip / puff, a face per
  note); `draw.c` draws a solid on the 240x240 RGB565 screen in 16-row bands, the way the FM-1's own app paints.
- `host/`: a gcc build for this pc (WSL): `wsl make -C fm1/host check && node fm1/host/check.js` compares every shape
  with the web's numbers (`_dev/solid-ref.json`) and draws `host/orb93.png`.
- `core/space.c`: the web's CURVED space (the hyperbolic tank: walls as arcs of the Poincare disk, the ball step on the
  hyperboloid); `core/drawspace.c` draws it with its mirrored copies, banded. Test: `wsl make -C fm1/host space &&
  node fm1/host/check-space.js` against `_dev/space-ref.json` (rerun `node _dev/space-ref.js` after a change to the
  web's curved space). Sabotaged 4 ways, each caught: the reflection's sign, cosh/sinh swapped, the corner radius,
  the arc direction. Frames: `fm1/host/curved5/6/7.png` (`./spacetest_float render N curvedN.ppm`).
- `core/melody.c`: the auto-notes melody, the same line as the web and the plugin: `wsl make -C fm1/host melody` replays
  the web's golden notes (`vst/slimehedron-core/src/tank/melody_golden.txt`, 6000 notes) and must match every one.
- `core/tank.c` + `core/goo.c` + `core/music.c`: the tank in normal space with its goo, the plugin's headless tank line
  for line. `wsl make -C fm1/host tank && node fm1/host/check-tank.js` runs the plugin's own tank (`host/tankref`, Rust,
  needs `~/.cargo` in WSL) and the C one through `host/scenes.txt`: every hit and every 30th tick must be the same
  double. `TANKDBG=1` makes both print every drop every tick, to find where two runs part.
- The goo has three builds (`core/goo.h`): exact (dense grids), `SH_GOO_HASHED` (the same numbers in 270 KB:
  `node fm1/host/check-tank.js tank_hashed.txt` after `wsl make -C fm1/host goo`) and `SH_GOO_LIGHT`, the device's
  (float, half the drops, 94 KB for the tank): `wsl make -C fm1/host goo-stats && node fm1/host/check-goolight.js`.
- `core/drawtank.c`: the normal tank drawn 2.5D (the web's canvas 3D view) in bands; `core/paint.h` the pixel helpers
  all three renderers share. `wsl make -C fm1/host draw && node fm1/host/check-drawtank.js` checks three camera turns and
  writes `host/tank0..2.png`.
- Portal space (`space = SH_SPACE_PORTAL` in the tank's settings): `wsl make -C fm1/host portal` runs the web's own
  portal checks (dev-portal) as numbers; `host/tank3.png` is a portal frame.
- The port's tickets: `_docs/specs/2026-11-11-fm1-port/spec.md`. The firmware base is SLOOP (Flah 2026-11-11); the
  device build comes with it (ticket 08). Never flash Flah's FM-1 without asking.
- `firmware/`: the firmware itself, as files that sit on top of SLOOP 2.8.5 (not vendored; `SLOOP_PIN` names the
  commit). `slime.c` is the bridge from the tank to SLOOP's sound engines. `wsl -e bash -lc 'sh fm1/firmware/check-host.sh'`
  builds SLOOP's DSP with the tank on this pc and checks notes, timing and microtonal pitch. GPL-3.0-only, as SLOOP.
- The test build lives in `downloads/FM-1/` at the top of the repo (the .fwsc, INSTALL-ON-FM1.bat, HOW-TO.txt,
  VERSIONS.txt): how to install it, rescue it and go back to stock. `sh firmware/build-device.sh` (WSL) rebuilds it; `sh firmware/emu-check.sh MS [KEYS]` runs it in
  fm1-emu's strict mode; `sh firmware/levels.sh` checks the mix; `node host/check-band.js` checks the band against the site.
- The device checks after a build (each in fm1-emu strict): `sh firmware/boot-check.sh` (power-on, the splash, the cast),
  `sh firmware/session.sh` (a whole session through every page, `host/session.py`, then a power cycle),
  `sh firmware/text-check.sh` (every knob on every page turned end to end: no text on the screen cut; the top line holds
  29 letters, a knob's column 7, SLOOP's small font is 8 px a letter), `sh firmware/project-check.sh` (REC's projects, saved while playing with no gap), `sh firmware/midi-check.sh` (MIDI in
  and out, the clock, 31-EDO bends, the MIDI page), `sh firmware/auto-check.sh` (the slime's chords and key journey), `sh firmware/learn-check.sh` (HOME's lessons: right, missed, in a scale between the keys), `sh firmware/vibes-check.sh` (HOME's moods, energy, light, and the switch to the advanced knobs: ADR 0016; a check that turns HOME's shape / spin / portals / notes knobs presses HOME first), `sh firmware/toggle-check.sh` (portals on and off while it plays: the same tank), `sh firmware/shape-check.sh` (a shape picked
  while it plays: the walls glide, the notes go on; host twin `make -C host reshape`), `sh firmware/liquid-check.sh` (the
  liquid fills, washes the sound, pours out of a broken wall, bursts), `sh firmware/stress.sh` (the top
  tempo, the fastest arp, every effect, a minute of mashed chords: no audio deadline missed, the audio under 95% of
  its deadline, the frames over 12 fps; `STRESS_SKIP=keys|fx|arp` leaves a part out to find what costs).
- `core/band.c`: the site's band (drums with fills, bass, chords), tables generated by `host/gen-band.js`.
