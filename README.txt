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
  .claude/rules/start-here.md       the way in for any AI, half a page (Claude and Grok both load .claude/ by themselves; Grok only
                                    after its folder is trusted: say yes when it asks, or start it with --trust)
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

WHERE I STOPPED (Claude, 2026-12-30, night). Whoever is next, person or AI, starts here
Branch: main, everything is merged. Not pushed: Flah pushes, or says so. The tag before-seven-ideas is main as it was before.
_docs/TECHSCAN.md shows as changed: another session's work, leave it out of your commits.

What Flah asked for last: "keep working on bug fixes on all apps", make passing work between AIs easy, the seven ideas
(_docs/specs/2026-12-30-seven-ideas/spec.md has each one's numbers), "remove mud and accentuate each part properly".

  Done and tested
  1. sound fingerprint (plugin, FM-1)     2. a slime dragged onto a knob, with a ring     3. reese bass by beat speed
  4. learn: "Inside a Sound" (paint six whistles, then squeeze a filter down to one)      5. low/high range on the echo, room, warmth
  6. eight tones, odd left, even right (plugin); "six tones" on the FM-1 (NEW 1.1)
  7. the simple and the full face are one patch (the switch was already there)
  mix, plugin: each part has its own eq and level (PartEq in vst/slimehedron-core/src/studio/mod.rs)
  mix, site: the tape effect ate 11 dB of the bass at 125 Hz, fixed; the melody eq, the kick and the old 120 Hz boost follow it
  mix, FM-1: measured, already balanced, not changed
  fixes: a damaged save no longer breaks the site; a click in the plugin's window is no longer flipped back by a late answer;
    no slime stands on a word or on the worm any more
  the browser suites ran, and each red one again alone, on the old version too. Fixed: one bug (the slimes on words), three suites that
    measured the wrong thing, two that did not know the new lesson. Five were red only while two ran at once. Two flicker, see KNOWN PROBLEMS
  downloads/ holds builds of all of this

  Half done: nothing.

  Next
  1. what Flah says about the mix, the simple face and the FM-1 (below)
  2. KNOWN PROBLEMS, top down. The first one is the biggest: what the plugin lacks next to the site
  3. small: no suite holds the little slimes to standing still (window._decorCheck in index.html once re-placed them every second at 1024x768;
     fixed, watched for 25 s at 8 sizes by hand). dev-crowding is where that check belongs

  Waiting on Flah
  - Mix, plugin: "gentle" (in the code now) or "big" (more bass and drums)? Clips 1 to 3 in Music\mix pass\Slimehedron; 4 and 5 are the website
    big, in PartEq's numbers: melody high-pass 110, -4.5 dB at 320, top +4, level -3; bass +6, -4 at 350; drums +6, +5 at 3800; chords +2.
    It puts the bass over the melody, against dev-mix's rule: that rule changes with it. Branches mix-1 and mix-2 are older tries, they can go
  - Idea 7: is the simple face simple enough, or should its look change?
  - Add what the plugin lacks (KNOWN PROBLEMS)?
  - NEEDS A HUMAN, below: the real FM-1, a real music program

HOW TO RUN AND TEST (Windows, Git Bash, from this folder)
  - site server: node _dev/serve.js 8765     after every edit: node _dev/dev-syntax.js, then node _dev/dev-loadtest.js
  - browser suites need Playwright (npm install playwright@1.66.1 in any temp folder; its browsers are on this pc already),
    found through NODE_PATH. They run hidden. _dev/SUITES.md says which ones
  - plugin sound: in vst/, cargo test --release -p slimehedron-core     its window: node _dev/dev-vstrings.js, dev-vstlook, dev-vstband
  - a mix you can listen to and measure: in vst/, cargo run --release -p slimehedron-core --example clips -- <folder>
  - FM-1: in WSL, sh fm1/app/build.sh, sh fm1/app/tests/build-bench.sh, then J=5 sh fm1/app/tests/all.sh

TRAPS (each one cost an hour)
  - Three or more browser suites at once make the timing ones fail. Run a failure alone before believing it, and on the old commit too.
  - Git Bash turns /index.html into a Windows path: put MSYS_NO_PATHCONV=1 in front.
  - A mix change moves the plugin's sound fingerprints on purpose: BLESS=1 cargo test ... --test fingerprint, and say so in the commit.
  - The rule for levels is dev-mix's: drums 6 under the melody (bossa and jazz 9), bass 3 to 10 under. An ear tool liked a louder band
    better; the rule won.
  - A dip at 300 to 400 Hz on the site's bass takes away the only part of it a phone can play (dev-bassmix 4).
  - Files here are CRLF or LF, mixed. Keep each file's own.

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
  - Plugin, not in it yet (measured against the site 2026-12-30): the auto adjuster (slow moods ring 12-13 notes a bar, the
    site 6-8), star / heart / rhombus / trapezoid / parallelogram, the scales Saba, Just Major and Overtone, making your own
    chord progression, the chord jackpot, undo, the site's shaded glass tank. A little less above 12 kHz.
  - There is no Mac plugin and no Mac installer. It needs a Mac to build and sign on (ADR 0006). When there is one, its
    installer shows the folder and lets you change it, like the Windows one (Flah 2026-12-30).
  - Two suites flicker, on the old version too, cause not found: dev-sing (torus: notes a bar, 4.4 to 6.2) and dev-slimeflow (1 [2d 6]: the
    sound opens with a step after a spill, 0.45 to 0.42).
  - _dev/dev-vstband.js timed out opening its page twice on 2026-12-30, then passed 7 times in a row: not reproduced.
  - _dev/dev-mix.js: pop's "bass under the melody" line wobbles from run to run, on old and new code alike.
  - The FM-1 rebuild has never run on a real FM-1. Pushed as hard as it goes, its sound uses 85% of its time in the
    emulator, 89% with "six tones".

CHANGELOG (say which AI did it)
  2026-12-30  Claude: everything merged into main, new builds in downloads/; no slime stands on a word any more; four tests fixed
  2026-12-30  Claude, on branches: FM-1 has "six tones", a melody of six sines on noizyboi's nz_tones; .claude/rules/start-here.md for any AI
  2026-12-30  Claude, on branches: site and plugin mix cleared up; the tape bug fixed; lesson "Inside a Sound"; the plugin's late-answer bug
  2026-12-30  on branches: a damaged save no longer breaks the site; the reese bass; effect ranges (sound only so far)
  2026-12-30  on branches: sound fingerprints (plugin, FM-1); knobs with rings in the plugin's window
  2026-12-30  plugin installer is one window with the site's art: it shows the VST3 folder (you can change it) and what else goes in
  2026-12-30  plugin: a double-click installer, Slimehedron-Setup.exe, next to the zip; tested in a temp folder, not signed
  2026-12-29  FM-1 rebuild finished in the emulator: NEW and NEW WILD in downloads/FM-1 and the LAB; plugin zip rebuilt
  2026-12-29  own licence, own beats, own swing; the plugin's separate parts can no longer clip; FM-1 rebuild started
  2026-12-29  folders tidied; the FM-1 checks delete their own recordings; WILD versions of the site and the FM-1
  2026-12-28  plugin: a track for each part, MIDI in and out, slime on the graphics card
  earlier     _docs/SLIMEHEDRON-HANDOFF.txt, section 7
