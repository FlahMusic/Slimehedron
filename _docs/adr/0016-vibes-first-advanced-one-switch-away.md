# 0016 Vibes first, every control one switch away, on the site, the plugin and the FM-1

Status: accepted 2026-12-21 (Flah). Spec: `_docs/specs/2026-12-21-vibes/spec.md`.

- Flah: "more intuitive and fun controls that rely more on vibes and less traditional boring shit ... give option to
  switch between the default vibes and advanced controls ... intuitive and clean enough for a kid or noob adult".
- Measured before: studio opened on 697 visible controls. In vibes it opens on 26.
- One idea in three places. A **mood** sets the whole band at once. The **vibe pad** is a slime you drag: calm to wild
  sideways, dark to bright up. **Advanced** is the rig exactly as it was; nothing was removed from it.
- The mood list lives in three files (index.html, the plugin's ui/index.html, slime_ui.c). `dev-vibes` fails if they drift.
- A lit mood is read from the band's real state, never from a flag: change the rhythm and no mood is lit.
- The plugin's moods leave the tempo alone: the DAW owns it.
- The FM-1 has no switch to spare, so HOME pressed on HOME swaps the four knobs. Vibes is its default too.
- Learn is untouched. Rules out: adding a control to the vibes view without taking one away.
