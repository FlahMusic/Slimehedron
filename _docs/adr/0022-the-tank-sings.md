# 0022: the tank sings

Status: accepted (2026-12-28). Flah: "make the algorithm that 'randomizes' the notes to tend to pull toward more melodic and pleasant
strings of melodic notes and chords ... subtle though and not some weird snappy looking thing".

**The problem.** The melody was only aimed when a ball was dropped in. Every bounce after that rang whichever wall came next, so half
the notes you follow leapt a fifth or more (52%).

**Decision.** Site, plugin and FM-1 do the same three things to a note the tank makes by itself:

- **The lean.** Just after a bounce the ball turns by at most 0.21 rad (12 degrees) toward the wall in reach whose note carries the line on best: steps are
  cheap, leaps cost, strong beats want the chord, rubs against notes about to sound cost, the tune of two bars ago is a little cheaper.
- **The octave.** A bounce rings its wall's own note, in the octave nearest the line. This changes what a wall means: its **name**
  is fixed, its octave is not. A tap, a strum, a seed, a lesson and the Penrose stairs ring the wall exactly as built.
- **The ghost.** Loudness is about half luck and half how well the note fits, so a wrong note is there but quiet. A fixed velocity stays fixed.

Also fixed: the hook never came back (its motif stored places, not moves), and the chord tones of neutral-third scales.

**Rejected.** Snapping a ball to a wall (looks fake). Silencing the wrong notes (that is where the play is). Lean alone, without the octave: only 7% less leaping.

**Numbers** (`dev-sing`, same seeds, off against on): a move 909 -> 601 cents; loud notes leaping a fifth or more 51% -> 21%; strong beats in
the chord 71% -> 90%; as loud, as tight on the beat, no more repeats. Nobody has judged it by ear yet. `SING.on=false` is the old tank.

**Known difference.** In the raga, maqam and gamelan scales the site's band plays a drone; the plugin's and the FM-1's play stacked thirds, as before. Each
ear follows its own band.
