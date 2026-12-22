# Slime and physics pass, the front door, the tools, the lessons

Status: done

## Done means
- Slime: the level you see drives the low-pass, echo, room and note length through one 0.45 s glide; a broken wall spills a share of the
  slime (0.3) and the sound opens with it. No jump: `dev-slimeflow` 1-2 (site), core tests (plugin), `liquid-check.sh` 5 (FM-1).
- A note sounds within 12 ms of the touch you see for 90% of hits (`dev-slimeflow` 4-5). Curved and impossible shapes keep time.
- A tick costs no more than before on any shape (before/after in the handoff).
- Front door: no scrolling on 7 screens, four different door moves, sound only after a touch (`dev-frontdoor`).
- Tools: clicks even to 1 ms, the arm turns on the click, a square is the studio's square (`dev-tools`).
- Lessons: a miss lights and plays the answer and waits; 19 lessons on 3 screens with every button on the screen, 44 px or more (`dev-teach`).

## Suites that asserted the old way
dev-burst (relaxParticles), dev-tools ("below the doors").
