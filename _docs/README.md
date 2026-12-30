# Slimehedron: where things live

**Just want the builds?** `downloads/`: `Slimehedron-Setup.exe` (the plugin; `Slimehedron-VST3.zip` is the same by hand) and `FM-1/` (the firmware, normal and WILD, each also rebuilt as NEW,
each with a double-click installer).

| Folder | What is in it |
|---|---|
| the top folder | the website itself: `index.html`, its scripts, pictures and icons. GitHub Pages serves it from here, so these files stay loose |
| `minis/` `kits/` `fonts/` `vendor/` `teachers/` | the site's slime pictures, drum kit pictures, font (the plugin builds it in too), 3D library, teachers' page |
| `downloads/` | the newest plugin and FM-1 builds. The one place builds go |
| `fm1-lab/` | the web page that plays the FM-1 firmware. Keeps the newest builds only; older ones are in git history |
| `vst/` | the plugin's code. `make-zip.cmd` builds the zip and the installer. `vst/target/` is a build cache, safe to delete |
| `fm1/` | the FM-1 firmware's code and its checks. They build in Linux (WSL, `~/fm1w`) and delete their own recordings |
| `app/` | a wrapper for a phone app, parked since July 2026 |
| `_docs/` | notes: this map, the handoff, decisions, specs, research, art rules |
| `_dev/` | the site's tests. Start at `SUITES.md` |
| `_art_in/` | drop new art here |

Folders starting with `_` never show up on the live site. Big source art, ads, videos and old copies are outside the repo, in
`C:\flah plugins\plinky-assets`.

# _docs: what is here

Agents: start at `../.claude/CLAUDE.md` (`CLAUDE.project.md` here is an identical copy: after any edit, copy the whole
file over). Tracker rules: `agents/`.

## Current (kept up to date)
- `SLIMEHEDRON-HANDOFF.txt`: state, decisions, every pass's notes, traps. Mirrors the claude.ai project copy.
- `GLOSSARY.md`: one name per thing. `CODING_STANDARDS.md`: review rules. `adr/`: decisions. `specs/`: feature specs.
- `slimehedron-vst-project.md`: the plugin port plan (ADR 0006).
- `LEARN-3D-GAMEPLAN.md`: lessons map + 3D plan (2026-10-24).
- `art/`: `ART-BRIEF.md`, `ART-PROMPTS.md` (the art pipeline and current prompts), `STYLE_GUIDE.md` (the crayon art rules).
- `DOMAIN-MOVE.md`: steps for the day a custom domain happens.
- `TECHSCAN.md`: the weekly web-audio tech scan log.

## Reference, not instructions (history and research; the code may have moved on)
- `research/`: what was read before building, one file a question (`slimehedron-learn-mode-guide.md`: teaching modes to kids).
- `art/old/`: older prompt packs.

## Retired (`retired/`): describe an older app. Do not follow.
Moved 2026-10-28: the 849-line `CLAUDE.md` (its still-true rules now live in `CODING_STANDARDS.md` and `.claude/CLAUDE.md`),
`HANDOFF.md`, `STATUS.md`, `SLIMEHEDRON_PROJECT.md` (said index.html was ~1,400 lines), `GAMEPLAN-MODES.md`,
`SOUND-ENGINE-V2.md`, `CURRICULUM.md`, `LESSONS.md` and `SYLLABUS.md` (17 lessons / 5 courses; it is 29 now),
`idea-share-a-jam-by-link.md` (built 2026-10-27, ADR 0003), `REVIEW-BRIEF.txt`.
2026-12-29: `JOURNAL.md` (design decisions with their pedagogy citations, up to 2026-10-08). Earlier: `landing.html` + `slimehedron-mascot.png`.
