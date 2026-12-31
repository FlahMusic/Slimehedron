# Seven ideas (Flah 2026-12-30)
Status: done

The ideas came from reading about a paid closed plugin. Ideas only: our own code, names, words and art, none of theirs, and Slimehedron
is never described as a version of it. One branch each (`idea-N-name`), each on top of the one before; `main` is untouched until all are proven.

Every idea: off (or as it was) until a person turns it on, so the sound fingerprint of every old patch stays the same, bit for bit.

| # | what | where | done means |
|---|---|---|---|
| 1 | sound fingerprint | plugin, FM-1 | every patch twice the same and as pinned; 3 breaks each turn red, and only the patches they reach |
| 2 | a modulator dragged onto a knob; a ring shows and sets how much | plugin | a drag by mouse and by keys/touch; the ring's reach is what the sound does (measured); saved with the song; no zipper noise |
| 3 | reese bass by beat speed in Hz | plugin | beat measured within 0.05 Hz of the knob on 4 notes an octave and more apart; every note's first 50 ms the same shape |
| 4 | kid demos: tones as bars; a filter narrowed to single whistles | site, learn | works by finger at 44 px; heard partials match the bars (measured); the narrow filter leaves one tone at least 20 dB over the rest |
| 5 | low/high bracket on every effect | plugin | an effect does nothing (under -40 dB) an octave and a half outside its bracket; wide open = the old sound bit for bit |
| 6 | sine stack: odd tones left, even right, each its own wobble | plugin, FM-1 | odd tones 20 dB down on the right and the reverse; each tone's wobble speed measured; no clipping, cost measured |
| 7 | a simple face and a full face on the same patch | plugin | a change on one face shows on the other; taste call goes to Flah before the look changes |

Done 2026-12-30. Measured on the FM-1 (`fm1/app/tests/tones-check.sh`): the sides 42 dB apart or more, each tone's wobble within 0.05 Hz of its own
speed, 89% of the sound's time at the very worst (85% without). Waiting on Flah: idea 7's look.
