# 0023: a drawing in the plugin

Status: accepted (2026-12-28). Follows ADR 0021. Flah: "yes and dont ask me common sense shit like that".

**Decision.** The plugin's window runs the site's own `doodle.js` and hands the engine the answer as one line of text: the outline, the pitches it
shakes at, how loud each is at each wall, its scale and the crayon lines. The song keeps that line, so a project plays its drawing with no window open.

- **No second solver.** Porting it to Rust would be two copies to keep alike. The engine only checks the line and makes the rings (`tank/drawn.rs`).
- **Two new parameters** (84 on, 85 its own notes), not a sixth value of "impossible": a longer list would move old projects' automation.
- **Memory** is freed on the main thread only (`Shared::take_drawing`); the audio thread just lets go of a copy.
- **A thin drawing** would ring 26 notes a bar: over 12 the oldest ball melts.
- **Subtraction budget.** One button (draw), in vibes and on the tank tab. Nothing removed: no control there makes a shape of your own.

**Not done.** The FM-1 (no room to draw, and the sums would have to be made beforehand).

**Proof.** Core `tank::drawn`, plugin `shared::tests`, `dev-vstdraw` (the window). `node _dev/drawn-golden.js` after changing `doodle.js`.
