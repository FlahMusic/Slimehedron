#!/bin/sh
# SPDX-License-Identifier: LicenseRef-FlahMusic
# Slimehedron for the FM-1: THE LIQUID (Flah 2026-12-14: "fill up the geometry gradually with a more simplified way to
# resemble it filling up with slime/liquid that isnt going to cause additional lag ... the built in auto slow/reverb wash
# thing that gradually fills until the geometries break, or how it could spill out or empty from broken walls"), in
# fm1-emu STRICT (after build.sh). Tempo 200, a new shape every 32 bars (38 s), auto notes on. Read at four
# moments (the same run, cut at each), slime.c sl_tdbg (.., shapes so far, .., the liquid x1000, the wash x1000, frames
# poured out, the most it held x1000):
#   1. 12 s: it has started filling, and the wash (the room and echo blooming, the notes softer: slime.c sl_slime_morph)
#      with it
#   2. 32 s: fuller, the wash deeper (it follows the liquid)
#   3. 41 s: brimming before the burst (the most it held near full), and it has poured out of a broken wall on the way
#   4. 47 s: burst into a new shape, the liquid gone with it, the wash opening again
#   5. (2026-12-22) the melody's notes swell with it: the release grows as it fills, shrinks after the burst, and the sound's
#      own value under it never moves. Sabotage: SLIME_EXTRA=-DSL_SAB_NOSWELL=1: 5 fails.
# Sabotage: SLIME_EXTRA=-DSL_SAB_NOWASH=1 (the liquid never reaches the sound): 1, 2 and 4 fail.
#   sh fm1/app/tests/liquid-check.sh
# (HOME first: the advanced knobs, where the tempo knob's last clicks turn the shape, not the mood)
set -eu
HERE0="$(cd "$(dirname "$0")" && pwd)"
FW="${FW:-$HOME/fm1w/slimehedron/fw/normal.fwsc}"
EMU="${EMU:-$HOME/fm1w/fm1-emu}"
O="${OUT:-$HOME/fm1w/slimehedron/out}/liquid"
ELF="${FW%.fwsc}.elf"
R="$HOME/local/root"; export LD_LIBRARY_PATH="$R/usr/lib/x86_64-linux-gnu"
. "$(dirname "$0")/tidy.sh"; tidy "$O"
rm -rf "$O"; mkdir -p "$O"
K="5000:PLAY,5090:PLAY^,5100:HOME,5160:HOME^,5300:SCL,5360:SCL^,5500:e2:120,5800:SCL,5860:SCL^,6000:e3:-1,6300:HOME,6360:HOME^,6500:e5:1"
cd "$EMU"
for cut in ${CUTS:-12000 32000 41000 47000}; do
  FM1_STRICT=1 FM1_NO_PLAY=1 FM1_DUMPRAM="$O/r$cut.ram" FM1_BENCH_KEYS="$K" ./target/release/fm1-live --fwsc "$FW" --flash-chip uc25hq80 \
    --midi none --shot $cut --lcd-only > "$O/r$cut.log" 2>&1 || tail -20 "$O/r$cut.log" &
done; wait   # (side by side: emulated time; a run that failed leaves no RAM dump, so the read below stops)
rd() { python3 "$HERE0/ramvar.py" "$ELF" "$O/r$1.ram" "$2" "$3"; }
python3 - "$(rd 12000 sl_tdbg 14)" "$(rd 32000 sl_tdbg 14)" "$(rd 41000 sl_tdbg 14)" "$(rd 47000 sl_tdbg 14)" "$(rd 12000 sl_mdbg 4)" <<'PY'
import sys
a, b, c, d, m = ([int(x) for x in s.split()] for s in sys.argv[1:6])
fails = 0
def ok(cond, msg):
    global fails
    print(("  PASS  " if cond else "  FAIL  ") + msg); fails += 0 if cond else 1
print(f"  (tempo {m[3]})")
ok(a[6] >= 80 and a[7] > 50, f"1. 12 s: filling ({a[6] / 10:.1f}%), the wash on with it ({a[7] / 10:.1f}%)")
ok(b[6] > a[6] + 150 and b[7] > a[7] + 150, f"2. 32 s: fuller ({b[6] / 10:.1f}%), the wash deeper ({b[7] / 10:.1f}%)")
ok(c[9] >= 850 and c[8] > 0, f"3. 41 s: it held {c[9] / 10:.1f}% at most, poured out of a broken wall for {c[8]} frames on the way")
ok(d[1] == c[1] + 1 and d[6] < 200 and c[7] > 300 and d[7] < c[7], f"4. 47 s: burst into a new shape ({c[1]} -> {d[1]}), the liquid down to {d[6] / 10:.1f}%, the wash opening ({c[7] / 10:.1f}% -> {d[7] / 10:.1f}%)")
ok(b[11] >= 3 and b[11] > a[11] and b[12] == b[13] + b[11] and c[11] >= 9 and d[11] < c[11] and a[13] == b[13] == c[13] == d[13],
   f"5. the notes ring longer as it rises and tighten as it goes (release +{a[11]}, +{b[11]}, +{c[11]}, +{d[11]}), the sound's own release untouched ({a[13]})")
print("the liquid fills, washes the sound, spills and bursts" if not fails else f"{fails} failed"); sys.exit(1 if fails else 0)
PY
