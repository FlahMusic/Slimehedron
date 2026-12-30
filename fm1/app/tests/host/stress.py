#!/usr/bin/env python3
"""The FM-1 pushed as hard as a person can push it, in fm1-emu: the top tempo (200), the busiest rhythm, the arp at its
fastest (1/16 triplets, 3 octaves), the dodecagon with portals, spin up, every part's effect on (fuzz, fold, crush),
the delay at its most repeats, and both hands mashing 4-note chords every 120 ms for a minute (the tank full of notes).
    stress.py keys OUTFILE      the key script (fm1-live FM1_BENCH_KEYS @FILE); on stdout, END <ms>
Read with stress.sh: no audio deadline missed after the boot, no late note, the frame rate's worst 5 s window."""
import os
import random
import sys

SKIP = os.environ.get("STRESS_SKIP", "")     # a part left out, to find what costs: fx, arp, keys

ev = []


def press(t, b, hold=90):
    ev.append(f"{t}:{b}"); ev.append(f"{t + hold}:{b}^")


def turn(t, e, n):
    ev.append(f"{t}:e{e}:{n}")


def note(t, n, hold=110):
    ev.append(f"{t}:n{n}"); ev.append(f"{t + hold}:n{n}^")


t = 5000                                    # past the splash (any key skips it; it waits for PLAY)
press(t, "SCL"); t += 600
for _ in range(8): turn(t, 2, 12); t += 120  # tempo to the top (200)
turn(t, 3, 5); t += 400                     # the rhythm: a busy one (samba's neighbourhood)
press(t, "HOME"); t += 500
press(t, "HOME"); t += 500                    # HOME again: the advanced knobs (vibes are the default)
turn(t, 2, 13); t += 500                    # the shape: the last ones (dodecagon / shards)
turn(t, 3, 12); t += 400                    # spin up
turn(t, 4, 1); t += 400                     # portals on
for v in range(4 if "fx" not in SKIP else 0):  # FX: each part's effect to the far end (fold / fuzz / crush), full amount
    press(t, "FX"); t += 400
    turn(t, 2 + 2, 7); t += 250
    turn(t, 2 + 3, 20); t += 250
    turn(t, 2 + 1, 12); t += 300            # drive / punch up
press(t, "FX"); t += 400
turn(t, 3, 20); t += 300                    # delay repeats up
if "arp" not in SKIP: press(t, "ARP")
t += 500                                    # the arp on, its page
turn(t, 3, 4); t += 300                     # rate: 1/16 triplets
turn(t, 4, 2); t += 300                     # 3 octaves
press(t, "PLAY"); t += 800
rnd = random.Random(7)
for i in range(500 if "keys" not in SKIP else 0):                        # a minute of 4-note chords, every 120 ms, all over the keyboard
    base = rnd.randrange(0, 20)
    for n in sorted({min(26, base + rnd.choice((0, 2, 4, 5, 7)) + k) for k in range(4)}):
        note(t, n)
    t += 120
t += 4000
END = t
open(sys.argv[2], "w").write(",".join(ev))
print("END", END)
