# Slimehedron glossary

One name per thing. Use these words in code comments, tests, UI copy discussions and prompts, so a person and an
agent mean the same thing. (Format follows the `GLOSSARY.md` convention used by the mattpocock skills:
`grill-with-docs`, `domain-modeling`, `code-review`, `wait-what` read it.)

## Rooms
- **Play**: the kids' door. Ultra-minimal. Tap the tank, pick a sound and a beat.
- **Studio**: the full rig: step grid, mixer, song files, undo, more settings.
- **Learn**: the lessons map and the lessons. A lesson owns the tank while it runs (`LAB`). No lesson speaks.
- **Listen first**: a round judged by ear plays nothing until the kid presses "listen" (it pulses); answers wait for it.
- **Part 2**: a lesson folded into another (ADR 0014): it runs straight after its parent's rounds and the lesson ends
  once. Never on the map alone (updown, findhome, intervals, song, names, uneven, rest, dynamic, rast, minorshapes). **Rounds**: 3 or 5 a lesson, never 10.
- **Copy the Beat**: the drum-grid echo (id `sayplay`, ADR 0013). **Drum colours**: kick purple, snare red, hi-hat
  yellow, in learn and in studio's step grid.
- **Names**: what a note is called in learn: do, Sa or 1 (the switch on the map, `noteName`). An arrow: a bit lower or higher than that.
- **Between the keys**: pitches a piano has no key for (the microtonal scales, and the block of lessons about them).
- **The big one**: the first beat of a cycle, in learn's words (the downbeat; sam). **Drone**: the home note and its fifth held under a tune.
- **Scale sheet** (ADR 0018, `#scaleSheet`): every key and scale, opened from the header's chord chip, in play and studio.
- **Learn** (FM-1): HOME's third set of knobs (lesson, names, scale, notes): it plays, the keys answer.
- **Inside a sound** (learn, `insideUnit`): six **whistles** (the tones one note is made of) painted as bars; its part 2 squeezes a **light** (a filter) over them
  until one is left. Not the plugin's **Eight tones**.
- **Tools**: four standalone windows (metronome, circle of fifths, chords, drum machine): full-screen toys that borrow
  studio's live controls, with the borrowed panel under "more".
- **Vibes / advanced** (ADR 0016): the two sets of controls. Vibes is the default (moods and the vibe pad); advanced is every
  control. Site: `body.vibes`, `#uiSeg`. Plugin: the same switch in its window. FM-1: HOME pressed on HOME.
- **Mood**: one tap that sets the whole band (scale, rhythm, wave, tempo, pad spot; `MOODS`, the FM-1's `SL_MOOD`). Seven, and
  **surprise**. Lit only while the band really is that. Not a kit and not a scale.
- **Weirder** (ADR 0019): the die pressed again: each surprise in a row goes deeper (a far scale in a tank with portals, then an impossible shape; a shard on the
  FM-1). **Aero glass**: the look of every control; the page under it stays crayon.
- **Offer** (ADR 0020, `#offer`): the one pill that shows for a few seconds and leaves: **go back** (the band before a roll of the die) and
  **keep that** (the last 30 seconds as a take, offered on pause; site). Not record.
- **WILD** (ADR 0025): the site (`?wild`, `wild.html`, `wild.js`) and the FM-1 (`-DSL_WILD`) with the plugin's jelly slime and band
  slimes, a separately named version to hold against the **normal** one. Not **Weirder** (the die).
- **Bend** (FM-1 WILD): HOME's fourth set of knobs: corners, squash, point, lean. The shape stays convex. Not a drawing.
- **Vibe pad**: the slime you drag: calm to wild (tempo, how busy), dark to bright (the filter). The FM-1's **energy** and
  **light** knobs. Not the band pad in advanced (`PAD`), which it moves.
- **Splash / doors / front door** (ADR 0017): the first screen. The **show** (the name, the hero slime in headphones, the bass, drum and
  keys slimes: each plays when tapped) over four doors that each **perform** their own move. The **arp**: the FM-1's power-on tune.
- **A miss teaches** (`teach()` in learn2.js): the sound again, the right answer lit (`.show`), a tap on it goes on. Not scored.
- **Teacher slime** (`.lgHost`): the lesson's own slime with what to do, always under the title.
- **Phone** (`PHONE_Q`): narrower than 820 px, or landscape and at most 500 px tall. Every phone rule uses it.
  A **landscape phone** (`body.lp`, `layLand`): studio's tank on the left with a **panel** on its right; play's floor
  buttons in the **gutters** beside its tank. The **floor** (`--floor`): what the open keybed takes from the foot; the
  tank and the floor buttons stand on it.

## The tank
- **Tank**: the glass shape notes bounce in. Drawn by the canvas (`#cv`) or the GPU (`tank3d.js`, `#cvGL`).
- **Wall**: one side of the shape. Every wall is a note (`edges[i].cents`). Ringing a wall = `LAB.strike(i)`.
- **Shape**: a 2D polygon (prism in 3D) or a **solid** (cube, octahedron...). Grow ops: **cut / puff / flip**.
- **Orb**: a solid with one face per note (`orbN`, N = the tank's notes, 12..124), faces spread by the golden angle and
  climbing low to high. Picked as "orb" in studio's shape menu; a new scale or range regrows it.
- **Space**: `normal`, `portal` (two **wormholes**, each holding a wall for a bar, then sliding on), `curved` (hyperbolic). `TSPACE`, not `SPACE` (that name is taken). On **auto**, play
  mixes them in on 1 reform in 3; studio does too, but only while the slime is on. A shape or space picked by hand stays.
- **Impossible shape** (site, `IMP_NAMES`, `_imp`): the Möbius strip, the Klein bottle, the torus and the Penrose stairs. Each
  is a flat **chart** where the physics runs, some of its sides **glued**: a **seam** sends a ball out of one side and in
  through its partner (mirrored when the glue **flips**). Each is its own space (no portal or curved). 2D draws the chart
  with the textbook arrows; 3D draws the real surface on the canvas (the GPU tank stands down). The Klein bottle's and
  the torus's notes are **floating bars** (struck from either side). The Penrose stairs' steps are **Shepard tones** (one
  pitch class in every octave under a fixed bell), so a lap of whole octaves climbs for ever.
- **Drawn tank** / **drawing** (site and plugin, ADR 0021, `DOOD`, `doodle.js`, `doodle-ui.js`): the tank made of what a person drew. Its **skin** is a drum skin of that
  shape; its **modes** (how the skin can shake) are the sound of every wall and the picture of the **shake**. **Its own notes**: the scale made of those
  same pitches (`SCALES.doodle`, there only once something is drawn). The **paper** (`#doodSheet`): where it is drawn. Not an impossible shape. In the plugin too (ADR 0023, `drawn.rs`, `ui/draw.js`).
- **View**: 3D (default) or 2D, a look, not a speed setting. The tank has one render look, glass (ADR 0012); the page's crayon art is
  not a tank look.
- **Ball / note**: a bouncing note. It plays when it hits a wall. **Shot** balls (`mute:1`) don't re-play their first hit.
- **Goo / slime liquid**: the particles that fill the tank. When the tank is full it **bursts** (the goo pours out as a sticky liquid,
  `gooBurstStep`, drawn as one skin, `burstBlobs`) and **reforms** into a new shape (~64 bars).
- **Spill** (site, plugin): a wall that breaks before the burst lets a share of the slime pour out (`SPILL`, `spill_tick`); the level, and
  the sound with it, drops and fills again. Not the **burst** (all of it, and a new shape). The **ear** (`slimeEar`, `slime_ear`): the one
  glide of the level that every sound reads.
- **Pane**: the front and back glass in 3D. Pane hits play soft chord tones and never feed the chord brain.
- **Spin**: the shape turning on its own axis (`rot`). Base spin is tempo-locked in play; a **flick** adds momentum (`SPINU`).
- **The line** (ADR 0022, `SING`, `sing.rs`, `sing.h`): the tune the bounces make together. **Lean**: the turn (at most 12 degrees) a ball gets
  just after a bounce, toward the note that carries the line on. **Ghost note**: one that fits badly, so it is quiet.
- **Seed**: hold-to-loop marker. Rings its spot once a bar. Does not feed the chord follower.
- **Strum**: a drag that starts on the rim and rings each wall it passes.
- **Chord jackpot**: the player's own taps/strums in one bar are exactly the sounding chord's tones -> reward.
- **Tap invite / tap bubble**: "tap to play notes and spin the shapes" on an empty play tank (`#tapInvite`). After the
  first tap it glides to the notes toggle and is gone for good. The slime is already on in play; nothing sounds before a touch.

## The music
- **Key / root**: `S.root` (MIDI note; the key menu shows the pitch class, the octave row sets the register).
- **Scale**: `S.scale`, one of 31, stored in **cents** (twelve are between the keys). The FM-1 has those and 21 more (52). The plugin has 28. A **whole tuning** (19-, 24-, 31-EDO, all
  notes) has every note of an evenly split octave, not a 7-note pick from it.
- **Chord brain**: picks the band's chord each bar (`curRootDeg`). **Chord follower**: `noteFeed()` lets played notes steer it.
- **Key journey**: the slime moves the key every ~90 s (not when pinned, `_keyPinned`).
- **Slime / slime mode**: the auto-jammer switch (`#slimeBig`, `S.slimeMode`): moves key, spin, shapes, sound knobs (**MODS**).
- **Auto-notes**: the slime dropping notes by itself (`#autoNotesBtn`, `S.autoNotes`). Off in play, on in studio. In play the
  toggle sits just under the tank, with the word "notes".
  It is a melody with motifs (`autoMelodyNote`), and it only runs while the slime is on.
- **Rain**: the old steady note drop (`spawnRain`, `S.rain`). Runs only while the slime is off. Not auto-notes.
- **Band**: bass + comp + pad (+ drums). **Kit**: a drum style (pop, rock, disco, bossa, jazz, ...).
- **The mix under the melody**: every part sits under the melody by a measured margin (`dev-mix`). **Kit trim**
  (`KIT_DB`) is a kit's fader after the drum glue compressor; **piece trim** (`PIECE_DB`) is one drum's level per hit.
  A **soft kit** (bossa, jazz) sits further under.
- **Room**: the reverb (`makeRoomIR`): a 1.3 s room whose top dies first, 16 ms pre-delay. **Stage**: where a note sounds
  left to right, the side of its wall (up to +-0.4, low notes centred, the low end mono).
- **Drum bus**: the drums' glue compressor, low-mid body and presence dip (the site's `initDrums`; on the FM-1
  `sl_drum_bus`, each kit's glue measured against the site's).
- **Loop** (FM-1): REC's take of a hand's notes, kept as places in the bar and cents above the key, so it follows the
  key journey. Not a recording of audio (the FM-1 has 1 MB of flash). Not a **Seed**.
- **Wall guard** (FM-1, `s.guard`): the device tank's extra rules so no note sticks to a wall: the site's spinContain,
  a rattle thrown back to the middle, a crawling note melted, the auto adjuster's room. Off, the tank is the plugin's.
- **Splash** (FM-1): the slime guy and his jingle at power-on; then the tank waits for PLAY.
- **Chord follower by hand** (FM-1 `hand_deg`, the site's manualRoot): the chord of the notes a hand played in the last
  1.6 s holds while it plays. A **progression** (CHORDS page, the site's CHORD_MODE) owns the harmony over it.
- **Pattern** (FM-1 DRUMS page): a person's 16-step drum pattern, played by the rhythm's drummer, no fills. Not the
  rhythm's own 4-bar pattern.
- **Page** (FM-1): one button, one job: tank (HOME), song (SCL), mixer (GLO), fx (FX), sound (ENV), chords (EDIT), drums
  (SEQ), MIDI (SAVE). The four knobs are its values, shown on the page's **panel** under the tank. A **view**: the same
  button again shows the page's next four (mixer: levels, pan, delay sends, reverb sends). The three left knobs (SELECT,
  ALGORITHM, PRESETS) are the melody's, bass's and chords' **sounds** on every page.
- **Session** (FM-1): everything set, written to flash by itself 3 s after the music stops, read back at power-on. (SAVE's
  three songs went 2026-11-20; SAVE is the MIDI page.)
- **Site drums** (FM-1, `slime_drums.c`): the site's `dHit` recipes synthesized on the device, piece for piece
  (`check-drums.sh` against the browser's own render). Not SLOOP's drum synth.
- **Popping portals** (FM-1, `s.worm_pop`): four wormholes, bigger than the site's two, each living a bar on a wall, then
  closing and opening on another; a trip ends on the grid. The site's two **gliding** holes are `worm_pop` 0.
- **Reshape** (FM-1): a shape (or a scale) picked while it plays. The same tank goes on (the notes in the air, the
  liquid, the clock); only the walls **glide** into the new shape in under half a second. Not a **reform** (the burst
  into a new tank at the end of a shape's life).
- **Liquid** (FM-1): the device's slime, one flat level instead of the site's goo drops. It rises over a shape's life,
  brims at the burst, **pours** out of a wall broken under its surface, and muffles the melody and chords as it rises
  (the **wash**). Not the plugin's or the site's goo.
- **Page decorations** (FM-1, `slime_ui.c`): the lake (`fm1/host/gen-scene.py`, loaded into RAM under the splash),
  the **minis** (five pastel slimes round the edges, hop on each bar's 1) and the **worm** (the site's wiggle worm,
  bottom right). Drawn under the tank through `st_bg_row`, only where a frame repaints.
- **Pose** (FM-1, `sl_tpose`): the tank as a physics tick left it, kept so the screen draws the tank as the speaker plays
  it (~75 ms behind the plan). Not the splash's `sl_pose` (the slime guy).
- **Triangle mixer**: `#triMix` (melody / drums / band). **Mixer**: studio's per-part volume/mute/solo (`MIX`).
- **Beat lock**: balls are steered so their hits land on the grid (`beatLock`, `b.tq`).
- **Auto adjuster**: gives each shape its own pace with auto-notes on (`AUTO`, `autoRoom`): a notes-a-bar aim from its
  size, a room of balls, and over the room the melody's oldest ball **melts** into the slime. Counts bars, not seconds.
- **Sync**: the one setting that lines up MIDI out and the visuals with what you hear. A tap-along measures your
  speakers' delay (Bluetooth is ~60-120 ms); the setting can also be nudged by hand. Not the MIDI clock.

## The FM-1 LAB (`fm1-lab/`)
- **FM-1 LAB**: the web page where FM-1 firmware is played in the browser (fm1-emu's wasm build in `fm1-lab/emu/`) and
  downloaded. Its **registry** is `fm1-lab/firmwares.json`, one entry per **build** (an id per build, `<family>-<date>`);
  `fm1-lab/tools/fm1lab.mjs` adds builds and writes the emulator's own list. Its handoff and changelog:
  `fm1-lab/README.md`.

## The plugin (`vst/`)
- **Core**: `slimehedron-core`, the engine with no dependencies (no plugin, no window). Also builds to WASM.
- **Headless tank**: the tank running in the core with no window: physics, goo and notes, nothing drawn.
- **Tick**: one fixed 60 Hz physics step. In the plugin it is counted in samples, never in screen frames.
- **DAW clock**: the host's tempo, play/stop and song position. The plugin's only clock.
- **Random seed**: the number the plugin's random numbers start from, so a song exports the same twice.
  Not a **Seed** (the hold-to-loop marker).
- **Bar lines** (plugin): where the DAW says its bars start (CLAP `bar_start`, `bar_number`); the band's bar 1 is the
  DAW's, through a time signature change. **Meter** (param 81): the DAW's time signature, or one picked over it.
- **MIDI tuning** (plugin, param 82): how MIDI out carries the exact pitch: **rounded** (nearest key), **MPE** (a channel
  and a pitch bend per note), **MTS-ESP** (ODDSound's microtuning link: the plugin is the **tuning master** and retunes
  the keys of the synths listening).
- **Parts** (plugin, param 86): melody, drums, bass and chords, each on an **output** of its own when "separate parts" is on. The **mix** is the first output.
- **Ring** (plugin, `ring.rs`, `ui/rings.js`): a **source** (one of four slimes: wobble, slime, hits, dice) dragged onto a knob moves
  that knob by itself; the ring round it is how far. Saved with the song. Not **MODS** (the slime's own slow wandering).
- **Reese** (plugin): the bass as two saws, the first in tune and its partner a fixed number of Hz above; the **beat speed** is that number,
  so it throbs as fast on a low note as on a high one.
- **Eight tones** (plugin, `tones.rs`): the melody as eight sines instead of a wave: the odd ones left, the even ones right, the note itself on
  both, each getting louder and softer at its own speed (**shimmer**: how far). The FM-1's melody sound **six tones** is the same idea with six
  (`nz_tones.c`, shared with noizyboi).
- **Range** (plugin, `range.rs`): the low and the high end between which the echo, the room or the warmth works. What is outside passes untouched.
  Not the tank's octaves. On screen: "where each effect works".
- **Band slimes** (plugin window, `.pal`): four, one a part, beside the tank. A tap hushes the part, a drag takes its MIDI. Not the minis.
- **Take** (plugin, `take.rs`): the last eight bars as they were played, handed over as a MIDI file. Not the FM-1's **Loop**, not audio.
- **Free play** (plugin): the tank going on by itself for 12 s after a touch while the DAW is stopped.
- **Asleep** (plugin): stopped, nothing ringing for half a second: the engine outputs silence and skips its work.

## The work (how a change gets made: `.claude/CLAUDE.md` has the full loop)
- **Pass**: one round of Flah's requests, from questions to the GitHub upload list.
- **Grill**: the question round before building. Facts the agent looks up itself; decisions go to Flah, all in one
  round, each with a recommended answer. Ends when nothing is silently assumed.
- **Spec**: what "done" means for one feature, written before the code: what a person can do, the numbers it must
  hit, which suites prove it, which old suites it changes. Lives in `_docs/specs/`.
- **Ticket**: one slice of a spec small enough to build and check in one sitting.
- **Prototype**: a throwaway page that answers one "does this feel right" question. Never shipped; its verdict is.
- **Suite**: a `_dev/dev-*.js` check (most drive a real browser). `_dev/SUITES.md` says which to run for what.
- **Gate**: a suite that runs first because it is fast and catches the worst things (`dev-syntax`, `dev-loadtest`).
- **Targeted run**: the suites for the area you changed. **Sweep**: every suite, one at a time, once, at the end.
- **Sabotage test**: break the feature on purpose and confirm the suite goes red. A suite that cannot fail proves nothing.
- **Control run**: the same suite on the previous commit, to tell a regression from a flaky box.
- **Flaky**: fails sometimes on unchanged code. Listed in `_dev/SUITES.md` until someone fixes the cause.
- **Review**: two separate reads of the diff: against `_docs/CODING_STANDARDS.md`, and against the spec.
- **Retro**: after a messy pass, what went wrong and which rule, check or doc stops it next time.
- **ADR**: a decision record in `_docs/adr/`. Reversing one means a new ADR that supersedes it.
- **Handoff**: `SLIMEHEDRON-HANDOFF.txt` (claude.ai project, mirrored in `_docs/`). The running history and state.
- **Retired**: `_docs/retired/`, docs that describe an older app. Never read them as current.
