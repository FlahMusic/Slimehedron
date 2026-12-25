# ADR 0020: nothing good is lost (go back, keep that)

2026-12-24. Status: accepted.

**Context.** Flah: "formulate criticisms with subagent and address with comparative analysis of similar software people pay
for". The comparison (`_docs/research/paid-music-apps.md`) found two things people pay for or complain about most: music they
could not save (Loopimal, half of the most helpful reviews), and randomizers that throw a good result away (Playbeat).
Our die overwrote the band, and a good minute with no recording running was gone.

**Decision.**
- After a roll of the die, one pill says "go back": the exact band before it. Pressed again, the roll returns. Site and plugin.
- The last 30 seconds of sound and notes are always held (site). Pausing offers "keep the last N seconds": a normal take.
- Both use the one **offer** pill: there for about 12 seconds, then gone. No permanent control was added. Never two at once.
- Record stays as it was, for a take someone plans.

**Also changed after the critique** (a second agent used the app as a paying customer; `dev-critic`):
- The die of ADR 0019 gets there sooner on the site and the plugin: portals on the 2nd press, impossible shapes from the 3rd.
  The FM-1 still takes one press more.
- The pad's wild end is wild: tempo 0.65 to 1.35 (was 0.8 to 1.2), the shape turns up to 3 times as fast, portals at the far edge.
- Studio on an upright phone or tablet opens with a short sheet of moods **under** the tank.
- Two first-run hints a room, not five. Play's button says "play" until something has sounded.

**Cost.** About 6 MB of memory while playing; a copy per audio block on the audio thread. No worklet (an old browser, a strict
CSP): no offer. The FM-1 has neither: no memory for audio, and turning its knob back already leaves the roll.
