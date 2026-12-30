# 0026: Slimehedron is ours, all rights reserved

2026-12-30. Flah: "start working on rebuilding so we can potentially sell it in the future or at least protect ourselves from
being robbed". Replaces the GPL-3.0-or-later the project had until this day.

- **The licence** is `LICENSE.txt`: free to use where FlahMusic offers it, the music made is the user's, nobody may copy, sell or
  rebrand it. Copies published before 2026-12-30 keep the GPL they came with: that cannot be taken back.
- **Nothing borrowed without a checked licence.** A part from somebody else must let us sell and close our own code (MIT, BSD, ISC,
  Apache-2.0, zlib, OFL for the font, MPL-2.0 per file). It goes into `THIRD-PARTY.md`. No GPL, no "free for personal use", no
  "found it online", no transcription of a commercial machine's or site's data.
- **Out**: `_patterns/` (chord files under the GPL, MIDI files of unknown origin) and the five drum beats and the swing numbers that
  came from it. The band's beats and feels are written here now (`KITS`, `grooveOf` in index.html).
- **The FM-1 is the one GPL place left** while `fm1/firmware/` sits on SLOOP (GPL-3.0-only). Its replacement, `fm1/app/`, sits on
  fm1-base (MPL-2.0 per file; "your own files may use any licence, closed ones included"), with our own sound engine, screen and
  buttons. Nothing is pasted from SLOOP into it: what our old files called in SLOOP is written again from our own plugin's code.
- **The check** is `node _dev/dev-ours.js`: no GPL outside the listed FM-1 paths, no `_patterns`, and no line of SLOOP in `fm1/app`.

Not legal advice. The repo is public, so anybody can still read the code; only a private repo stops that.
