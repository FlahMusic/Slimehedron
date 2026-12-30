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

WHERE IT STANDS (2026-12-29)
In progress: making it safe to sell, and hard to copy.
  1. Licence and borrowed parts: DONE, not pushed. All rights reserved; the five borrowed drum beats and the swing table
     replaced with our own; the borrowed pattern folder is out of the repo. The plugin's 150 core tests pass.
     Still to do: rebuild the plugin zip, run the site's wider test sweep.
  2. FM-1 rebuild in fm1/app/: IN PROGRESS. New base: fm1-base (MPL-2.0, may be sold), read from
     "C:\flah plugins\FM1 LYRA\vendor\fm1-base" and never edited there. Ours: the sound engine (sound.c), drums
     (slime_drums.c), maths (maths.c), conductor (slime.c), screen (slime_ui.c), panel helpers (slime_hw.c).
     Done: the sound bench (tests/bench.c), every sound levelled (tests/trim.py), tuning checked, the full mix within about
     1 dB of the old version's.
     Next: finish the first device build (fm1/app/build.sh, in WSL), run it in the pc simulator and in fm1-emu, look at
     screenshots, check every label fits, check the audio never misses its deadline, build WILD, then put both in
     downloads/FM-1 and the FM-1 LAB.
     The old firmware (fm1/firmware/, GPL base) stays the working one until the new one passes. Paste nothing from it that
     came from SLOOP.
  3. After that: drop the GPL parts, update LICENSE.txt section 4, fm1/README.md and the LAB pages.

NEEDS A HUMAN
  - Listen to the five new beats (pop, rock, disco, bossa, jazz) and, later, the new FM-1 sounds.
  - Try the new firmware on a real FM-1 once it is ready.
  - Pick: normal or WILD.   - Try the plugin in a real music program.
  - The repo is public, so anyone can read the code. Making it private may need a paid GitHub plan to keep the site up.

KNOWN PROBLEMS
  - _dev/dev-mix.js: pop's "bass under the melody" line wobbles from run to run, on old and new code alike.
  - The FM-1 rebuild has never run on a real FM-1.

CHANGELOG
  2026-12-29  own licence, own beats, own swing; the plugin's separate parts can no longer clip; FM-1 rebuild started
  2026-12-29  folders tidied; the FM-1 checks delete their own recordings; WILD versions of the site and the FM-1
  2026-12-28  plugin: a track for each part, MIDI in and out, slime on the graphics card
  earlier     _docs/SLIMEHEDRON-HANDOFF.txt, section 7
