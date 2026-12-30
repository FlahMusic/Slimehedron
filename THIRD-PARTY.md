# Third-party attributions — Slimehedron

Slimehedron is © 2026 FlahMusic (Flah), all rights reserved (see `LICENSE.txt`). The parts below belong to other
people and keep their own licenses.

The plugin's parts are listed in `vst/installer/THIRD-PARTY-NOTICES.txt`, which also ships inside the plugin.

---

## Drum beats and swing

Ours. Every beat and every swing setting in `index.html` was written for Slimehedron (the five that were once worked
out from other people's MIDI were replaced on 2026-12-29). They use what a style is known for (four on the floor, a
backbeat on 2 and 4, the bossa nova clave), which belongs to nobody. No audio, MIDI files or samples ship with
Slimehedron: every sound is synthesized live.

---

## Typeface

**Quicksand** — Andrew Paglinawan · https://fonts.google.com/specimen/Quicksand
Licensed under the **SIL Open Font License 1.1**, which expressly permits redistribution and
embedding. Shipped inline in `index.html` as a base64 woff2 (variable, weights 400–700), so
Slimehedron makes **zero external network requests** — no CDN, no IP leak, and it still works
on locked-down school networks.

---

## Artwork

Mascot, background and slime artwork are generated with Midjourney under a paid membership.

---

## The band generator (chords, bass, drum fills)

Added 2026-10-06. The backing band's chord rhythms, basslines and drum fills are **generated at
runtime from rules**, not played back from anybody's pattern files. The rules live in the `FEELS`
table in `index.html` and encode ordinary, documented genre conventions — the kind of thing stated
in any method book or free online lesson:

- bossa nova chord hits on 1, the & of 2 and 4 (and &1, 3, 4 in the second bar), bass root on 1 and
  fifth on 3 — *tunableapp.com, "Bossa Nova Rhythm"*
- jazz comping: the Charleston (1 + &2), its reverse (&1 + 3), Freddie Green four-to-the-bar, the
  Red Garland &2 + &4, and chord anticipation on the & of 4 — *jazz-library.com, "Jazz Comping"*
- disco four-on-the-floor with off-beat open hats — *MusicRadar, "How to program a typical disco
  drum beat"*
- disco bass alternating octaves on eighth notes — *UJAM, "The Ultimate Guide to Nu Disco"*
- drum fills at the end of 8- or 16-bar phrases — *MusicRadar, "Learn how drum fills work"*

**No third-party MIDI, audio or notation was copied, converted or embedded for this.** A rhythmic
convention is a fact about a style, not a protected work; the cited pages are where those facts
were checked, not sources any material was taken from. Nothing here requires attribution — it is
listed for transparency.

The older rule still stands and is unchanged: no `.mid` file is ever shipped to or parsed by the
browser.

---

## three.js (the 3D tank)

`vendor/three-slime.js` is a subset of **three.js r186 (0.186.1)** — © 2010-2026 three.js authors,
**MIT License** · https://threejs.org · https://github.com/mrdoob/three.js — bundled with esbuild from
the build recipe in `_dev/three-build/`. The full MIT notice is kept at the top of the file. It is served from this site only; nothing is fetched
from anywhere else.

---

## The FM-1 firmware and the FM-1 LAB

The rebuilt firmware (the builds named NEW) stands on **fm1-base** (Charles Vestal) and **felucca-bsp** (Leo Kuroshita,
Hügelton Instruments, and contributors), **MPL-2.0** · https://github.com/charlesvestal/fm1-base ·
https://github.com/hugelton/felucca-bsp · used unchanged, their source is at those addresses · license text:
https://www.mozilla.org/MPL/2.0/. Its system screens use the **Barlow** typeface (SIL Open Font License 1.1).

The older builds:

The firmware builds in `downloads/FM-1` and `fm1-lab/firmwares` stand on **SLOOP** (isod89, after Felucca by Hügelton
Instruments), **GPL-3.0-only** · https://github.com/isod89/sloop-fm1 · full text in `fm1/firmware/COPYING`. The LAB's
emulator is **fm1-emu**, MIT.

---

*Corrections welcome. If you are a rights holder listed above and want an entry changed or
removed, email flahobino@gmail.com.*
