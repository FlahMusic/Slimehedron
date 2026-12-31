# FM-1 LAB

A one-page site to **play custom M-VAVE FM-1 firmware in the browser** (the real firmware on an emulated FM-1) and
**download it** for your own synth. It is the first page of a larger site with the same art direction.

Live path: `<site>/fm1-lab/` (GitHub Pages serves this folder as it is; no build step).

> **Future dev (human or Claude): read this file first, then keep it true.** Every change to this page, its tools or
> its firmware list gets a line in the [Changelog](#changelog) at the bottom, newest first, in the same commit. That
> changelog is how the next session picks up where you left off.

---

## Quick start

```sh
# from the repository's root
python -m http.server 8765          # any static server
# open http://127.0.0.1:8765/fm1-lab/
node fm1-lab/tools/fm1lab.mjs check # every registered file present, its hash and size right
```

Press **POWER** on the page, then **Start** on the device. Sound needs that click (browsers block audio until one).

## What is where

```
fm1-lab/
  index.html          the page: hero, player, firmware cards, install steps, "add your own". Inline CSS + JS, no framework
  firmwares.json      THE REGISTRY: one entry per build, newest first. The page reads it; edit it (or use the tool)
  firmwares/          the .fwsc packages the registry points at (one file per build; old ones stay)
  tools/fm1lab.mjs    add / sync / check (Node 18+, no dependencies)
  emu/                fm1-emu's browser build (MIT, Joakim Eriksson): the emulator the player embeds
    firmwares.json    GENERATED from ../firmwares.json by `fm1lab.mjs sync` (never edit by hand)
    LICENSE-fm1-emu.txt, FM1-EMU-VERSION.txt   its licence; which commit and version this copy is
  README.md           this file
```

How it fits together: `index.html` fetches `firmwares.json` and builds the picker, the info panel and the cards from
it. The player is an `<iframe>` of `emu/index.html?embed=1&chip=uc25hq80&fw=<id>`, loaded only when POWER is pressed
(the wasm is 3.4 MB). The emulator reads `emu/firmwares.json` and fetches `../firmwares/<file>`. Same origin, so the
page also fits the frame's height to the device and re-tints its orange Start button teal (from outside, at load).

## Add a firmware (the common job)

1. Build it. For Slimehedron: `sh fm1/app/build.sh ship` in WSL makes `downloads/FM-1/slimehedron-fm1-NEW.fwsc`; run
   its checks (`sh fm1/app/tests/all.sh`) and write its `downloads/FM-1/VERSIONS.txt` entry.
2. Register it (one id per build: `<family>-<YYYY-MM-DD>`, a letter after the date for a second build that day):
   ```sh
   node fm1-lab/tools/fm1lab.mjs add downloads/FM-1/slimehedron-fm1-NEW.fwsc \
     --id slimehedron-2026-12-02 --name Slimehedron --version "round 4" \
     --summary "One line a person understands" \
     --change "What is new, in plain words" --change "Another thing" \
     --base "fm1-base" --flash "UC25HQ80 and P25Q80" --author FlahMusic \
     --license "All rights reserved" --source https://github.com/FlahMusic/Slimehedron/tree/main/fm1 --default
   ```
   It copies the file into `firmwares/`, hashes it, puts the entry first, and writes `emu/firmwares.json`.
3. Check: `node fm1-lab/tools/fm1lab.mjs check`, then serve and open `/fm1-lab/?fw=<id>`: POWER, Start, play a little.
4. Commit (never push: the owner uploads). Add a Changelog line below.

A different firmware (not Slimehedron) works the same way: its own `--family`, name, licence and source. The emulator
runs any FM-1 `.fwsc` update package; `chip=uc25hq80` emulates the newer flash (units sold since autumn 2026), drop
it from `emuSrc()` in `index.html` for a firmware that only knows the stock Puya part.

Registry fields: `id` (unique, `a-z0-9-`), `family`, `name`, `version`, `date`, `file`, `sha256`, `bytes`, `base`,
`flash`, `author`, `license`, `status` (`test` | `stable` | `retired`), `summary`, `changes[]`, `source`. `default` (top
level) is the build the page starts with. `status: "test"` shows a "test build" chip.

## The emulator copy (`emu/`)

From [joakimeriksson/fm1-emu](https://github.com/joakimeriksson/fm1-emu), MIT: keep `LICENSE-fm1-emu.txt` beside it and
the credit in the footer. This copy: see `emu/FM1-EMU-VERSION.txt`.

**Our one change**, in `emu/main.js` (search `FM-1 LAB patch`): a catalog with `"hub": false` lists only its own
firmware (upstream appends every FM-1 Firmware Hub firmware it has not listed). Re-apply it after an update.

To update it (WSL, Rust with the `wasm32-unknown-unknown` target):

```sh
cd ~/fm1w/fm1-emu && git pull && bash web/build.sh
D=~/fm1w/fm1-emu/web/dist; T="/mnt/c/flah plugins/plinky/fm1-lab/emu"
cp $D/index.html $D/style.css $D/main.js $D/persistence.js $D/tryout.js $D/worklet.js $D/jit.js $D/fwsc.js $D/fm1_web.wasm "$T/"
cp ~/fm1w/fm1-emu/LICENSE "$T/LICENSE-fm1-emu.txt"; (git -C ~/fm1w/fm1-emu rev-parse --short HEAD; grep -m1 ^version ~/fm1w/fm1-emu/Cargo.toml) > "$T/FM1-EMU-VERSION.txt"
# re-apply the patch in emu/main.js, then:
node fm1-lab/tools/fm1lab.mjs sync
```

Useful emulator URL options (on `emu/index.html`): `embed=1` (device only), `fw=<id>`, `chip=uc25hq80`, `mhz=120`.

## Art direction (keep it)

Y2K soft club, early Frutiger Aero: sleek digital optimism. Minimal and modern, one idea per section, lots of air.

- **Colour:** muted pastels, mostly seafoam and teal (`--sea-*`, `--teal-*` tokens at the top of `index.html`), a little
  lilac, sky and peach. Text is deep teal ink, never pure black.
- **Materials:** frosted glass (`.glass`: blur, a top gloss, a white hairline), brushed metal (`.metal`: hairline
  stripes over a chrome gradient), soft focus, a little bloom (teal glows, never neon).
- **Type:** Michroma for display and labels (wide, tracked), Manrope for text, JetBrains Mono for hashes and code.
- **Motion:** slow and soft. The WebGL aurora (`#aura`, drawn at 1/6 size and blurred), the turning wireframe
  dodecahedron (the Slimehedron), the ring of light on primary buttons (`@property --spin`), scroll-driven reveals
  (`.rise`, `animation-timeline: view()`), a view transition when the firmware changes. **Everything stops for
  `prefers-reduced-motion`.**
- **Stack:** plain HTML, CSS and a module script; no framework, no bundler, no external scripts. Fonts from Google
  Fonts only.

New pages of the larger site: copy the `:root` tokens, `.glass`, `.metal`, `.btn` and the aurora; same nav pill.

## Gotchas

- **The service worker:** the main app's `sw.js` (repository root) controls this folder too; it skips `/fm1-lab/` on
  purpose (a cached `firmwares.json` would hide new builds). Keep that line.
- **`downloads/FM-1/` is the owner's folder** (the newest build, its installer .bat, HOW-TO, VERSIONS), never this page's
  download link: those come from `fm1-lab/firmwares/`. `node _dev/dev-downloads.js` checks the two are the same build.
- **Jekyll** turns this README into `README.html`; harmless. Never add a `.nojekyll` (a project rule).
- **No public installer yet.** Installing needs SLOOP's web installer around the file; it runs locally
  (`downloads/FM-1/INSTALL-ON-FM1.bat`). A public install page (SLOOP's `web/make_site.py` can build one) is the owner's
  call: these builds have never run on a real FM-1.
- Big binaries: each `.fwsc` is ~600 KB, the wasm 3.4 MB. Retire old builds (`status: "retired"`, or remove the entry
  and its file) when the folder grows past a few dozen.

## The rest of the project

This repository is **Slimehedron** (a browser music toy and kids' music app, plus this FM-1 firmware and a plugin):
- `.claude/CLAUDE.md`: how work is done here, the hard rules (never `git push`, never run deploy scripts, never create
  `.nojekyll`, never flash the owner's FM-1).
- `_docs/SLIMEHEDRON-HANDOFF.txt`: the running history and state of everything (newest at the bottom of section 7).
- `fm1/README.md`: the firmware's code and its checks. `_dev/SUITES.md`: the site's test suites.

## Changelog

Newest first. One line per change: the date, what changed, why. **Add yours in the same commit.**

- **2026-12-30** NEW 1.1 (`slimehedron-new-2026-12-30` and its wild one) takes the place of NEW 1.0: one more melody sound, "six tones". (Claude)
- **2026-12-29** Added `slimehedron-new-2026-12-29` and `slimehedron-new-wild-2026-12-29`: the firmware rebuilt on fm1-base, all our
  own code (ADR 0026). The default stays the 2026-12-28 build until NEW has been tried on a real FM-1. The page's words follow.
- **2026-12-29** Tidied: the registry keeps the newest builds (wild, 2026-12-28, 2026-12-24c). The eight older ones are in git
  history (`git show 45a5626:fm1-lab/firmwares/<file>`). A new build pushes the oldest out. An old `?fw=` link opens the default.
- **2026-12-28** Added `slimehedron-2026-12-28` (round 10, now the default): the bounces make a tune (ADR 0022).
- **2026-12-24** Added `slimehedron-2026-12-24c` (round 9, now the default): the shape comes back after a deep surprise (`vibes-check.sh` 2).
- **2026-12-24** Added `slimehedron-2026-12-24b` (round 8, now the default): glass panels, surprise goes deeper (`vibes-check.sh` 2).
- **2026-12-24** Added `slimehedron-2026-12-24` (round 7, now the default): learn on HOME, four ear lessons in any scale (`learn-check.sh`).
- **2026-12-22** Added `slimehedron-2026-12-22` (round 6, now the default): notes start softer and ring longer as the slime rises,
  and tighten up when it pours out (`liquid-check.sh` 5).
- **2026-12-21** Added `slimehedron-2026-12-21` (round 5, now the default): vibes on HOME (moods, energy, light), HOME again
  for the advanced knobs (`fm1/firmware/vibes-check.sh`, ADR 0016). `sw.js` v188.
- **2026-12-15** Added `slimehedron-2026-12-15` (round 4, now the default): shapes and portals change while it plays
  (`fm1/firmware/shape-check.sh`, `toggle-check.sh`), the slime back as a liquid with no lag (`liquid-check.sh`), the
  synth voices and their tables run from RAM (11-18% more frames in fm1-emu). `sw.js` v186.
- **2026-12-02** Added `slimehedron-2026-12-02` (round 3.1, now the default): every word fits the FM-1's screen
  (`fm1/firmware/text-check.sh`), the arp at the melody's level, SEQ opens on the kit. `sw.js` v182.
- **2026-12-01** First version (owner: "build an html page that allows you to playtest the FM1 firmware, and setup a
  simple way to download the firmware file ... so that any claude dev session can understand the layout easily and add
  onto it"). The page, the registry with two Slimehedron builds (2026-12-01 round 3, 2026-11-30), `tools/fm1lab.mjs`,
  fm1-emu 0.5.1 (31d9ac0) in `emu/` with the hub patch; `sw.js` skips `/fm1-lab/`. Checked: the emulator boots the
  firmware from the registry (headless Chromium, 1.6x real time), no sideways scroll at 1440 and 390 px. Not checked
  by a machine: sound in a real browser, a MIDI keyboard, Safari.
