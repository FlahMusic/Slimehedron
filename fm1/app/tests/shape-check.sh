#!/bin/sh
# SPDX-License-Identifier: LicenseRef-FlahMusic
# Slimehedron for the FM-1: a SHAPE picked while it plays (HOME knob 1), in fm1-emu STRICT (after build.sh).
# Flah 2026-12-14: "change shapes on fly too without it resetting note data, it should flow smoothly and not jittery".
# PLAY, auto notes on (HOME knob 4), 7 s; the hexagon turned down to the triangle; 4 s; up to the octagon; 1 s. Read at
# three moments (the same run, cut at each), slime.c sl_tdbg (notes in the tank, shapes so far, .., its walls, the glide
# x100) .. and the notes played:
#   1. before: notes in the tank, the hexagon
#   2. 1 s after the triangle: the same tank (no new shape started), the glide done, 3 walls, notes in it, notes played
#      while it glided
#   3. 1 s after the octagon: the same tank, 8 walls, notes in it
# Sabotage: SLIME_EXTRA=-DSL_SAB_SHAPERESET=1 (the knob starts a new tank, the old way): 2 and 3 fail.
#   sh fm1/app/tests/shape-check.sh
set -eu
HERE0="$(cd "$(dirname "$0")" && pwd)"
FW="${FW:-$HOME/fm1w/slimehedron/fw/normal.fwsc}"
EMU="${EMU:-$HOME/fm1w/fm1-emu}"
O="${OUT:-$HOME/fm1w/slimehedron/out}/shape"
ELF="${FW%.fwsc}.elf"
R="$HOME/local/root"; export LD_LIBRARY_PATH="$R/usr/lib/x86_64-linux-gnu"
. "$(dirname "$0")/tidy.sh"; tidy "$O"
rm -rf "$O"; mkdir -p "$O"
K="5000:PLAY,5090:PLAY^,5400:HOME,5460:HOME^,5600:e5:1,12000:e2:-3,16000:e2:5"
cd "$EMU"
for cut in 11800 13000 17000; do
  FM1_STRICT=1 FM1_NO_PLAY=1 FM1_DUMPRAM="$O/r$cut.ram" FM1_BENCH_KEYS="$K" ./target/release/fm1-live --fwsc "$FW" --flash-chip uc25hq80 \
    --midi none --shot $cut --lcd-only > "$O/r$cut.log" 2>&1 || tail -20 "$O/r$cut.log" &
done; wait   # (side by side: emulated time; a run that failed leaves no RAM dump, so the read below stops)
rd() { python3 "$HERE0/ramvar.py" "$ELF" "$O/r$1.ram" "$2" "$3"; }
python3 - "$(rd 11800 sl_tdbg 11)" "$(rd 13000 sl_tdbg 11)" "$(rd 17000 sl_tdbg 11)" <<'PY'
import sys
a, b, c = ([int(x) for x in s.split()] for s in sys.argv[1:4])
fails = 0
def ok(cond, m):
    global fails
    print(("  PASS  " if cond else "  FAIL  ") + m); fails += 0 if cond else 1
ok(a[0] > 0 and a[4] == 6, f"1. before: {a[0]} notes in the tank, {a[4]} walls, {a[1]} shapes so far")
ok(b[1] == a[1] and b[0] > 0 and b[4] == 3 and b[5] == 100 and b[10] > a[10], f"2. 1 s after the triangle: the same tank ({b[1]} shapes so far), {b[4]} walls, the glide {b[5]}% done, {b[0]} notes in it, {b[10] - a[10]} notes played meanwhile")
ok(c[1] == a[1] and c[0] > 0 and c[4] == 8 and c[5] == 100, f"3. 1 s after the octagon: the same tank ({c[1]}), {c[4]} walls, {c[0]} notes in it")
print("a shape picked while it plays glides in, the notes going on" if not fails else f"{fails} failed"); sys.exit(1 if fails else 0)
PY
