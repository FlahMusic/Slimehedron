# 0021: draw anything and it rings

Status: accepted (2026-12-24). Flah: "surprise me and hallucinate the craziest most badass shit u dont think conceivable and try it out".

**Decision.** A person draws anything; its filled outline (8 to 26 walls) is the tank, and its sound is computed from its shape:
the lowest 16 modes of a drum skin held at that edge (the wave equation, solved in a worker). A wall hit rings each mode as far as
the skin moves there. The same modes, slowed, are the shaking you see.

- **In tune.** Only the partials are the drawing's. The lowest is always the loudest, so walls play the band's scale and chords. Long walls low, short walls high.
- **Its own notes** is opt-in: a scale of the drawing's own pitches (partials and scale matched, Sethares 1993). Off by default: the band's bass and pads have ordinary overtones.
- **It rides the impossible shapes' road** (`_imp==='doodle'`): canvas drawing, flat physics, no portals or curved space. Its walls never open, because a dented shape has no safe way out; a crowded tank melts its oldest ball.
- **Upright.** A flick whirls it and it settles back; the tank's constant turn is left out, so a cat stays a cat.
- **Kept** on the device, in song files and in links (whole numbers, 24 lines, 700 points, checked on the way in).
- **Subtraction budget.** One button was added (draw) and nothing removed: no existing control makes a shape, and play has no shape menu.

**Rejected.** Playing the drawing's raw pitches by default (out of tune with the band). Recorded or guessed timbres (then the shape would not matter).

**Not done.** The plugin and the FM-1. The solver is plain arithmetic and could go into the Rust core; the FM-1 would need shapes worked out beforehand.

**Proof.** `dev-doodle`: square and circle against the textbook, and the Gordon-Webb-Wolpert pair (two shapes, one sound) within 1.4 cents. `dev-doodletank`: the page.
