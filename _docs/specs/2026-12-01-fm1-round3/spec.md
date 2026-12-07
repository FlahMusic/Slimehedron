# FM-1 round 3 (+ the site's chord charts)

Status: in-progress

Flah, 2026-12-01 (whole message in the handoff). Grilled the same day; answers: prisms get coloured caps, then real
3D solids; the key never moves by itself unless SONG x2 "key: moves" is on; the new chord charts go on the site too;
Möbius, Klein bottle and Penrose stairs all three, "really make it look mathematically impossible and crazy".
Research: `_docs/research/2026-12-01-chord-charts.md`.

## Rules for the whole round
- SEL (the SONG page, button SCL) is the master key and scale. A key or scale change reaches everything at once: the
  chords page, the presets, the auto player, the arp, the keypad lights, the band.
- Every setting in exactly one place (HOW-TO). A page's knob that does nothing gets a job that belongs to that page.
- Each ticket: a check that fails on the old behaviour (host bench or fm1-emu), sabotaged; check-host, boot-check,
  session.sh, stress.sh, levels green; HOW-TO and VERSIONS updated; a build in `_fm1-firmware/`.

## Tickets
01 GOO OFF (the device only). The slime liquid is not stepped or drawn on the FM-1 (the core keeps it: the plugin's
   checks). Reforms run on the "new shape every" clock only; the burst party fires on a reform; the muffle goes.
   Done means: stress.sh worst 5 s window over today's 13.4 fps, session.sh's over 35.9; RAM freed stated.
02 LFO = RANDOMIZE. The slime switch goes. LFO toggles randomize (its LED) and opens its page; four knobs, 0 = off:
   SHAPES (portals pop at uneven times, walls break sooner, a wall vanishes for a bar, the shape morphs to a new one),
   HANDS (timing and velocity of melody, bass and chords: a player's spread, never past 1/32 note or +-20 velocity),
   DRUMS (ghost notes, an off-beat late or early, a piece swapped for its kin on a weak hit, weak hits dropped; the
   1 and 3 kick and the 2 and 4 snare are never touched), CHORDS (voicing: inversions, an added 9 or sus on a held
   chord, never changing the root). The key journey: off unless SONG x2 "key: moves".
   Done means: each knob at 0 leaves the output note for note as with randomize off; at full, the measured spread
   stays inside its bounds; drums never drop a strong-beat hit (host bench, 64 bars per kit).
03 CHORDS FOLLOW THE SCALE (FM-1 band.c, then the site). A progression is degrees + a colour (triad, 7, 9, sus2,
   sus4, add9, 6, 7sus4); its chords are built from the scale in use. "slime" becomes AUTO. A key or scale change
   rebuilds every chord diatonically. More chords than a chart has continue it by function (the research's moves),
   never repeating the last chord. New charts (research), no song names, the scale's own first. The page's top line
   says the key ("key: d dorian").
   Done means: for every 7-note scale and every chart, every chord tone is in the scale (host bench, 52 scales x 12
   keys); changing the scale keeps the degrees and leaves 0 notes outside; a 4-chord chart stretched to 8 has 8
   chords, no two neighbours the same, each move one of the table's; no chart is named after a song.
04 AUTO NOTES ON HOME KNOB 4 + THE SCALE ON THE KEYS. Knob 4: auto notes on / off. Your keys take over for 4 bars;
   4 bars with no key and the auto player plays again (the site's melody, in the key). On HOME, the keys in the scale
   are lit (all of them in an all-notes tuning); a key you play blinks; keys still snap to the nearest scale note.
   Done means: a key silences the auto player within a bar and it returns after 4 empty bars (fm1-emu); the lit keys
   are exactly the scale's pitch classes in 12 keys x 7 modes (host).
05 DRUMS PAGE: RHYTHM. SEQ x2 is kit, tune, rhythm, swing (decay goes, its default kept); RHYTHM leaves SONG, whose
   knob 2 becomes "key: pinned / moves" (from SONG x2; SONG x2 keeps the chord pace and the shape's life).
06 ARP ON THE MELODY. The arp plays the notes you hold (pattern, rate, octaves, gate as now); the top F# key toggles
   HOLD (latched notes keep going; the key's own note does not play). With chords running and no key for 4 bars the
   arp keeps going on its own: chord tones on the strong steps, a 9th / 2nd or a passing tone on the weak ones, the
   last step of a chord leading by step into the next chord's tone. The chords part no longer arps.
   Done means: held notes only (host: 0 notes outside the held set); HOLD keeps them after release; the idle arp's
   strong steps are 100% chord tones, its weak steps include tensions (9th/2nd) 15-40% of the time, and the step
   before a chord change lands a step or less from a tone of the next chord in 80%+.
07 CAPS. Every prism gets its front and back faces in colour (the walls' glass and rim treatment, its own tint), so a
   pentagon reads as a solid like the triangle does. Done means: drawtanktest "caps": the face's middle pixel differs
   from the page by at least half a side wall's; fps not under ticket 01's.
08 REAL SOLIDS. Cube, octahedron, dodecahedron, icosahedron (and an orb) as tanks: notes bounce off true 3D faces
   (the site's solidSub), drawn in bands, a face per note. Done means: solidtest against `_dev/solid-ref.json`;
   fm1-emu worst window over 25 fps with 12 balls; 0 balls outside over 120 bars.
09 IMPOSSIBLE SPACES, done properly:
   - MÖBIUS: a strip with one half-twist; notes ride it and come back mirrored; its single edge is every wall.
     Drawn as the twisted band in 3D, turning.
   - KLEIN BOTTLE: the square glued to itself (one pair of sides straight, one flipped): a note leaving the right
     comes in on the left upside down; walls float inside; drawn as the bottle passing through itself.
   - PENROSE STAIRS: four flights that climb forever round a loop; each step a note, each lap a little higher in a
     Shepard tone (the pitch climbs forever too).
   Done means: each one's own physics check (a ball's exit and re-entry as the topology says, 0 escapes over 120
   bars); a frame of each reviewed by eye and shown to Flah.

10 THE GOO, REDONE (Flah, later the same day: "the goo does not react realistically at all ... it lags because u make so
   many individual objects that persist instead of all joining together to make a big singular unit that slowly just
   grows as it collects the few particles that fall off note impacts"). Research first (how games and sims do a
   growing blob: metaball / SPH merge / a single soft body with an absorbed-mass counter), then one body that grows
   on the site; on the FM-1 only if it costs nothing (stress.sh's frames, session's).
11 RANDOMIZE ON THE SITE: the FM-1's four amounts in studio, under the advanced settings, the same rules (the backbone
   never touched, nothing at 0).
12 THE STUDIO MENU, CLEANED: compared with leading music software (what they share, where we are weak), then fixed.

## Done so far (2026-12-01)
01 goo off (stress worst window 13.4 -> 26-36 fps); 02 randomize (rand-check.sh, 3 sabotages); 03 on the FM-1
(charttest, 3 sabotages; the site's half still open); 04 auto notes + the scale lit (autonotes-check.sh, a sabotage);
05 the drums page's rhythm, SONG's key journey. 06-12 open.

09 ON THE SITE (2026-12-07, Flah: "make sure the shapes are being added correctly here too like my non euclidian or
weird polygonal shaped stuff ... feel free to get more elaborate"): the Mobius strip, the Klein bottle, the torus (added:
the Klein bottle without the flip) and the Penrose stairs, in studio's shape menu ("impossible") and play's 3D cycle; star
and heart now in the menu too. A flat chart with glued seams (index.html IMPOSSIBLE SHAPES), the real surface drawn in
3D on the canvas. dev-impossible (74 checks; 5 sabotages, each red). The FM-1 half of 09 is still open.

## Not checked by a machine
How any of it sounds or feels; whether the impossible spaces read as impossible on a 240 px screen.
