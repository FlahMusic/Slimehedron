# 0025: WILD is a second, named version

2026-12-29. Flah: "try and implement all the new wild shit into the FM1 and website ver, but make it a separate noted
version diff in the name so i can do A/B comparison to see."

- **Site**: `wild.html` opens `?wild`, which loads `wild.js` over the same `index.html`. It wraps global functions (`draw`,
  `trackGain`, `midiCap`, `playNote`, `midiMsg`, `setPlaying`) from outside. The jelly is the one part inside `tank3d.js`,
  behind `window.WILD`. Not a copied index.html: two 860 KB files would drift apart in a week.
- **FM-1**: the same sources with `-DSL_WILD=1`, a file of its own. Without the flag the build is byte for byte the last one
  (sha 682fd797), which is the proof that A is untouched. The saved-session format is shared, so a bent shape is not saved.
- **Not carried over.** Site: no separate live outputs (a browser has one stereo out; a band slime dragged out gives that part's
  WAV and MIDI). FM-1: one stereo out, no files to drag (its parts already have a MIDI channel each).
- **What ends it**: Flah picks. The winner's parts move into the normal version and this split goes.
