# Learn as one road, and microtonal scales everywhere
Status: done

Why and what: ADR 0018. Done means:
1. Every new lesson can be finished by ear with the right answers, and a wrong answer is never counted (`dev-road`).
2. `cycle` in 4, 3 and 8: a tap within 0.18 s of the big one counts, any other does not, one a round.
3. The quarter tone, rast's third and slendro/pelog are asked of the synth within 2 cents of their written pitch (`dev-tuning` measures the walls).
4. The names switch renames every ladder and is kept.
5. The sheet: every scale of `SCALES` in play and studio, vibes and advanced; a tap sets it and pins it; every button 44 px or more,
   nothing off the screen at 360x640, 390x844, 844x390, 820x1180, 1440x900.
6. `anyjam`: every scale, every note a button of 44 px or more.
7. Landscape phone: every bar of every ladder on the screen.
8. FM-1: `learn-check.sh`, `text-check.sh`, `vibes-check.sh`.
Old behaviour changed: dev-play (play has no drone scales), dev-harmony (the chip toggles the lock), dev-map (side stones, order).
