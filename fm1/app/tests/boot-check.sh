#!/bin/sh
# SPDX-License-Identifier: LicenseRef-FlahMusic
# Slimehedron for the FM-1: power-on in fm1-emu STRICT (after build.sh). Flah 2026-11-18: a slime guy splash with a
# jingle, then the tank, and nothing plays until PLAY; 2026-11-21: headphones slide onto his head, a twinkly melody into
# a big open 7th chord, the name, the fade. A key is pressed stopped at 5.0 s, PLAY at 6.5 s.
#   sh fm1/app/tests/boot-check.sh
# 1. the splash shows (seafoam pixels on screen at 1.5 s) and is gone by 4.5 s (the tank, "press play")
# 2. the headphones come down onto his head (their pink cushions on screen at 1.5 s, none at 0.6 s), his little synth
#    drops into his hands (its dark screen at 2.0 s, in front of him; none at 0.6 s), and the stars pop with the twinkle
#    (gold pixels at 1.8 s, none at 0.6 s)
# 3. the jingle plays: the twinkle (peaks over 3000 between 1.2 and 2.1 s) and the chord (between 2.2 and 3.6 s)
# 4. then silence until a key (every sample under 100 from 4.4 to 5.0 s): nothing plays by itself
# 5. stopped, a key plays its note (a peak over 1000 from 5.0 to 5.6 s) and drops no ball into the still tank (a run to
#    6.0 s with the same key: the tank's ball count, sl_mdbg[5], is 0)
# 6. PLAY starts the music (peaks over 3000 from 7.5 s)
# 7. the page round the tank (2026-11-21): the lake's sky in the top left (blue pixels at 8 s), the pink mini slime in
#    its corner, the worm bottom right (saturated pastel pixels), a new colour on him a beat later (8.0 s against 8.7 s)
#    Sabotaged 2026-11-21: the lake layer off (the lake, minis and worm checks red), the worm off (the worm check red).
# 8. the minis answer a hand (2026-11-23, slime_minis.h): a key while stopped (5.0 s: no beat hops then) makes exactly ONE
#    mini hop; with no key (4.64 against 4.90 s) none moves. Playing (2026-11-25), they hop in turn: in every 120 ms look
#    the minis moving are all downbeat ones (0 2 4) or all backbeat ones (1 3), and both groups hop
set -eu
HERE0="$(cd "$(dirname "$0")" && pwd)"
FW="${FW:-$HOME/fm1w/slimehedron/fw/normal.fwsc}"
EMU="${EMU:-$HOME/fm1w/fm1-emu}"
O="${OUT:-$HOME/fm1w/slimehedron/out}/boot"
R="$HOME/local/root"; export LD_LIBRARY_PATH="$R/usr/lib/x86_64-linux-gnu"
. "$(dirname "$0")/tidy.sh"; tidy "$O"
rm -rf "$O"; mkdir -p "$O"
cd "$EMU"
# every time here counts from a first screen that begins 407 ms after power-on (the first base's); this one's is read, and
# all of them move by the difference (fm1-base waits longer before it starts the screen)
FM1_STRICT=1 FM1_NO_PLAY=1 FM1_DUMPRAM="$O/first.ram" ./target/release/fm1-live --fwsc "$FW" --flash-chip uc25hq80 --midi none --shot 1500 --lcd-only > "$O/emu0.log" 2>&1
BOOT=$(python3 "$HERE0/ramvar.py" "${FW%.fwsc}.elf" "$O/first.ram" sl_boot_ms); D=$((BOOT - 407)); echo "  the first screen begins at $BOOT ms"
[ "$BOOT" -gt 0 ] && [ "$BOOT" -lt 1000 ] || { echo "  FAIL  the first screen begins within a second of power-on"; exit 1; }
K="$((5000 + D)):n7,$((5200 + D)):n7^"
FM1_STRICT=1 FM1_NO_PLAY=1 FM1_BENCH_KEYS="$K,$((6500 + D)):PLAY,$((6590 + D)):PLAY^,$((7900 + D)):n0,$((7990 + D)):n0^" ./target/release/fm1-live --fwsc "$FW" --flash-chip uc25hq80 \
  --midi none --shot $((10000 + D)) --lcd-only --record "$O/rec" > "$O/emu.log" 2>&1 || { tail -20 "$O/emu.log"; exit 1; }
FM1_STRICT=1 FM1_NO_PLAY=1 FM1_DUMPRAM="$O/stopped.ram" FM1_BENCH_KEYS="$K" ./target/release/fm1-live --fwsc "$FW" --flash-chip uc25hq80   --midi none --shot $((6000 + D)) --lcd-only > "$O/emu2.log" 2>&1 || { tail -20 "$O/emu2.log"; exit 1; }
NB=$(python3 "$HERE0/ramvar.py" "${FW%.fwsc}.elf" "$O/stopped.ram" sl_mdbg 8 | awk '{print $6}')
python3 - "$O" "$NB" "$D" <<'EOF'
import os, sys
import numpy as np
from PIL import Image
o = sys.argv[1]; D = int(sys.argv[3]); fails = 0
def ok(c, m):
    global fails
    print(("  PASS  " if c else "  FAIL  ") + m); fails += 0 if c else 1
fr = sorted(f for f in os.listdir(o + "/rec") if f.endswith(".ppm"))
def frame(ms): return np.asarray(Image.open(o + "/rec/" + fr[min(len(fr) - 1, (ms + D) // 16)]).convert("RGB")).astype(int)
def count(ms, rgb, tol=8, rows=None):
    a = frame(ms)
    if rows: a = a[rows[0]:rows[1]]
    return int(((abs(a[..., 0] - rgb[0]) < tol) & (abs(a[..., 1] - rgb[1]) < tol) & (abs(a[..., 2] - rgb[2]) < tol)).sum())
s1, s2 = count(1500, (143, 228, 196)), count(4500, (143, 228, 196))   # the slime's body (RGB565 0x8F38)
ok(s1 > 3000, f"the splash shows at 1.5 s ({s1} seafoam pixels)")
ok(s2 < 50, f"and is gone by 4.5 s ({s2})")
h0, h1 = count(600, (255, 109, 181), 14), count(1500, (255, 109, 181), 14)   # the cushions (0xFB76)
ok(h0 < 20 and h1 > 200, f"the headphones come down onto his head ({h0} cushion pixels at 0.6 s, {h1} at 1.5 s)")
f0, f1 = count(600, (33, 32, 66), 10), count(2000, (33, 32, 66), 10, (110, 160))   # the synth's screen (0x2108), at his tummy
ok(f0 < 10 and f1 > 60, f"his synth drops into his hands ({f0} screen pixels at 0.6 s, {f1} at 2.0 s in front of him)")
def warm(ms): a = frame(ms); return int(((a[..., 0] > 220) & (a[..., 1] > 150) & (a[..., 2] < 170)).sum())   # gold stars (0xFE47), fading into the page
g0, g = warm(600), warm(1800)
ok(g0 == 0 and g > 10, f"stars pop with the twinkle ({g0} gold pixels at 0.6 s, {g} at 1.8 s)")
a = np.abs(np.frombuffer(open(o + "/rec/audio.raw", "rb").read(), "<i2").astype(int)); fs = 44118
pk = lambda t0, t1: int(a[int((t0 + D / 1000) * fs) * 2:int((t1 + D / 1000) * fs) * 2].max())
tw, ch, q, k, m = pk(1.2, 2.1), pk(2.2, 3.6), pk(4.4, 5.0), pk(5.0, 5.6), pk(7.5, 10.0)
ok(tw > 3000 and ch > 3000, f"the jingle: the twinkle (peak {tw}, 1.2..2.1 s) and the chord (peak {ch}, 2.2..3.6 s)")
q1, q2 = pk(4.4, 4.7), pk(4.7, 5.0)   # what is left is the jingle's own echoes (the delay): under 1.5% of it and still falling; a note is 50% and more
ok(q < 0.015 * ch and q2 <= q1, f"then nothing plays by itself: the jingle's echoes die away ({q1}, then {q2}, 4.4 to 5.0 s)")
ok(k > 1000, f"stopped, a key plays its note (peak {k} from 5.0 to 5.6 s)")
nb = int(sys.argv[2])
ok(nb == 0, f"and drops no ball into the still tank ({nb} balls in it at 6.0 s)")
ok(m > 3000, f"PLAY starts the music (peak {m} from 7.5 s)")
f8, f87 = frame(8000), frame(8700)
sky = int(((f8[18:50, 0:60, 2] - f8[18:50, 0:60, 0]) > 20).sum())
pink = count(8000, (255, 178, 222), 22, (28, 50))
def worm(a):
    w = a[214:240, 192:232].reshape(-1, 3); sat = (w.max(axis=1) - w.min(axis=1)) > 60
    return int(sat.sum()), (w[sat].mean(axis=0) if sat.sum() else np.zeros(3))
n8, c8 = worm(f8); n87, c87 = worm(f87)
ok(sky > 800 and pink > 40, f"the lake behind the tank ({sky} sky pixels top left) and the minis ({pink} pink pixels at the top-left one)")
ok(n8 > 60 and np.abs(c8 - c87).sum() > 20, f"the worm bottom right ({n8} pixels of him), a new colour a beat later (moved {np.abs(c8 - c87).sum():.0f})")
AT = [(20, 38), (220, 42), (18, 214), (52, 228), (150, 230)]   # SL_MINI_AT (slime_ui.c)
def box(a, i): x, y = AT[i]; return a[max(0, y - 20):min(240, y + 13), max(0, x - 12):min(240, x + 13)]
def moved(t0, t1): return [i for i in range(5) if np.abs(box(frame(t1), i) - box(frame(t0), i)).sum() > 300]
mk, m0 = moved(4900, 5160), moved(4640, 4900)          # (stopped: no beat hops; the key at 5.0 s)
ok(len(mk) == 1 and not m0, f"the minis answer a hand: a key moves {len(mk)} mini (#{mk}), no key moves {len(m0)}")
# (2026-11-25) playing, they hop in turn: minis 0 2 4 on the downbeats, 1 3 on the backbeats, never both at once
win = [moved(t, t + 120) for t in range(7000, 8600, 120)]
mixed = [w for w in win if w and not (set(w) <= {0, 2, 4} or set(w) <= {1, 3})]
seen = set(i for w in win for i in w)
ok(not mixed and seen & {0, 2, 4} and seen & {1, 3}, f"the minis hop in turn on the beat: {len(win)} looks, {len(mixed)} with both groups at once, seen {sorted(seen)}")
print("power-on behaves" if not fails else f"{fails} failed")
sys.exit(1 if fails else 0)
EOF
