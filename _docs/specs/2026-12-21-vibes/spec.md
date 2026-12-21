# Vibes and advanced

Status: done

## What a person can do
- Tap a mood (sunny, sleepy, party, spooky, space, rainy, game, or surprise) and hear a whole band change.
- Drag the slime: calm to wild, dark to bright, while it plays.
- Switch to advanced for every control, and back. The choice is remembered.
- Play has four moods and surprise where the wave names were (the waves are still there in advanced).
- FM-1: HOME's knobs are mood, energy, light, shape. HOME again: shape, spin, portals, notes.

## Done means
- Studio opens on at most 30 controls (was 697); the plugin window on at most 24.
- Each mood lands its scale, rhythm and wave (site and FM-1: its tempo too), and is the only one lit.
- Calm to wild is 1.5 times the tempo, with no creep after going back and forth.
- Dark is measurably darker at the output (spectral centre down at least 10% on the FM-1, 25% on the site).
- Every word whole, every site target 44 px, on 8 screens from 360x640 and 667x375 up.
- FM-1: the choice, mood, energy and light survive power off; at least 30 pictures a second in every mood.

## Proof
`dev-vibes`, `dev-vstlook` (7), `fm1/firmware/vibes-check.sh`. Older suites start on advanced (`_dev/browser.js`,
`SLIME_UI=vibes` for the other).
