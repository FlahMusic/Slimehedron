SLIMEHEDRON
===========
Read this first, person or AI. It is kept current after every change. Newest facts at the top of each list.

WHAT IT IS
A music toy and a children's music-theory app. Notes bounce inside a glass shape full of slime; every wall is a note,
and a band plays along. All sound is made by code, no recordings. Three versions, one repo:
  site      index.html and its scripts     free to use, on GitHub Pages; rooms: play, studio, learn
  plugin    vst/ (Rust)                    a VST3 for music programs
  FM-1      fm1/                           firmware for the FM-1 pocket synth
Each of the site and the FM-1 also has a WILD version, to compare with the normal one.
Owner: Flah. All rights reserved (LICENSE.txt, _docs/adr/0026).

WHERE THINGS ARE
  .claude/CLAUDE.md                 the rules for working here, and how a pass runs
  _docs/README.md                   a map of every folder
  _docs/GLOSSARY.md                 one name per thing
  _docs/SLIMEHEDRON-HANDOFF.txt     the long history, every pass
  _docs/adr/                        decisions; never undo one without writing a new one
  _dev/SUITES.md                    which tests to run for what
  downloads/                        the newest plugin and FM-1 builds, the only place builds go

STANDING DECISIONS (do not ask again)
  - Work through the plan without waiting. Bring Flah only taste calls and hands-on tests, as one-line questions.
  - Replies short and plain. No windows popping up on the pc: tests run hidden.
  - Never push to GitHub unless Flah says so that time. Commit on this pc. Finish on the main branch.
  - Never install anything on Flah's FM-1. Flah does that.
  - Test recordings and build leftovers get deleted at the end of every pass.
  - Site first by default. FM-1 and plugin work when asked.
  - Sell-ready: nothing borrowed under GPL in the site or plugin, and the FM-1 is being rebuilt so it has none either.
  - The crayon art stays. New controls must replace or fold an old one.

WHERE IT STANDS (2026-12-30)
IN PROGRESS: seven ideas from Flah, one at a time, a branch each (idea-N-name, each on top of the one before). main is the safe copy
until all are proven. The plan with its numbers: _docs/specs/2026-12-30-seven-ideas/spec.md
  1. sound fingerprint, plugin and FM-1        done  (idea-1-fingerprint)
  2. a slime dragged onto a knob, with a ring  done  (idea-2-mod-ring), plugin
  3. reese bass set by beat speed in Hz        done  (idea-3-reese), plugin
  4. kid demos in learn: tones as bars, a narrowing filter   not started: needs browser tests, and Flah is gaming (no GPU work until they say)
     (its branch, idea-4-kid-demos, only holds the damaged-save fix and dev-badsave)
  5. a low/high range on every effect, plugin
     done but for its window test (idea-5-effect-ranges): run dev-vstrings and dev-vstlook when Flah is done gaming, look at the mix page
  mix pass (for every project, how-to on the team board): two changes wait for Flah's ears, branches mix-1-less-mud and mix-2-band-up, clips in
     Music\mix pass\Slimehedron. Merge only what Flah picks, then BLESS the fingerprints. The site's turn comes after the gaming hold
  6. sines side by side, odd left and even right    plugin done but for its window test (idea-6-sines). FM-1: waits for noizyboi's nz_tones.c, still being
     worked on in its folder. Bring that one over when it is finished, don't build a second
  7. a simple face and a full face on one patch, plugin: ask Flah before the look changes
     the switch is already there (vibes / advanced, ADR 0016). Left: prove that a change on one face shows on the other, then ask Flah about looks
Waiting on Flah, not part of the seven: fix the site's thin bass, and add what the plugin lacks (KNOWN PROBLEMS)?

BEFORE THAT (2026-12-29)
Making it safe to sell, and hard to copy: BUILT, waiting on Flah's ears and a real FM-1. Nothing of it is pushed yet.
  1. Licence and borrowed parts: done. All rights reserved; five drum beats and the swing table are our own now; the borrowed
     pattern folder is out. The plugin zip is rebuilt with the new licence.
     Since 2026-12-30 it also comes as an installer: downloads/Slimehedron-Setup.exe (same files as the zip).
  2. FM-1 rebuilt: done, called NEW. fm1/app/ stands on fm1-base (MPL-2.0, may be sold), read from
     "C:\flah plugins\FM1 LYRA\vendor\fm1-base" and never edited there. Same pages, moods, lessons and tank; our own sounds, drums,
     maths, screen and panel code. In downloads/FM-1 (normal and WILD, each with its own INSTALL .bat) and in the FM-1 LAB
     (fm1-lab/), where it plays in a browser. Checked only in the pc emulator.
  3. Next, once Flah says NEW is good on the real FM-1: it takes over the plain file names, the LAB opens with it, and the
     old GPL firmware goes (fm1/firmware, and the second half of LICENSE.txt section 4). fm1/firmware is frozen until then;
     paste nothing from it that came from SLOOP.
  4. Later, for selling: a public install page for the FM-1 (it runs from a .bat on Flah's pc now), and a signed plugin.

NEEDS A HUMAN
  - Listen: the five new beats (pop, rock, disco, bossa, jazz) and the FM-1's new sounds. Which ones got worse?
  - Put NEW on the real FM-1 (downloads/FM-1/INSTALL-NEW-ON-FM1.bat). It has never run on one.
  - Pick: normal or WILD.   - Try the plugin in a real music program (downloads/Slimehedron-Setup.exe).
  - The repo is public, so anyone can read the code. Making it private may need a paid GitHub plan to keep the site up.

KNOWN PROBLEMS
  - Site: the tape effect's saturated copy comes out 192 samples (4 ms) late, so mixed with the dry sound it cuts 12 dB at
    125, 375, 625... Hz. The plugin lines them up. Fixing it makes the site fuller and about 3 dB louder: level it again after.
  - Plugin, not in it yet (measured against the site 2026-12-30): the auto adjuster (slow moods ring 12-13 notes a bar, the
    site 6-8), star / heart / rhombus / trapezoid / parallelogram, the scales Saba, Just Major and Overtone, making your own
    chord progression, the chord jackpot, undo, the site's shaded glass tank. A little less above 12 kHz.
  - There is no Mac plugin and no Mac installer. It needs a Mac to build and sign on (ADR 0006). When there is one, its
    installer shows the folder and lets you change it, like the Windows one (Flah 2026-12-30).
  - _dev/dev-mix.js: pop's "bass under the melody" line wobbles from run to run, on old and new code alike.
  - The FM-1 rebuild has never run on a real FM-1. Pushed as hard as it goes, its sound uses 85% of its time in the emulator.

CHANGELOG
  2026-12-30  on branches: a damaged save no longer breaks the site; the reese bass; effect ranges (sound only so far)
  2026-12-30  on branches: sound fingerprints (plugin, FM-1); knobs with rings in the plugin's window
  2026-12-30  plugin installer is one window with the site's art: it shows the VST3 folder (you can change it) and what else goes in
  2026-12-30  plugin: a double-click installer, Slimehedron-Setup.exe, next to the zip; tested in a temp folder, not signed
  2026-12-29  FM-1 rebuild finished in the emulator: NEW and NEW WILD in downloads/FM-1 and the LAB; plugin zip rebuilt
  2026-12-29  own licence, own beats, own swing; the plugin's separate parts can no longer clip; FM-1 rebuild started
  2026-12-29  folders tidied; the FM-1 checks delete their own recordings; WILD versions of the site and the FM-1
  2026-12-28  plugin: a track for each part, MIDI in and out, slime on the graphics card
  earlier     _docs/SLIMEHEDRON-HANDOFF.txt, section 7
