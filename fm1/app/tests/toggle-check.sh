#!/bin/sh
# SPDX-License-Identifier: LicenseRef-FlahMusic
# Slimehedron for the FM-1: PORTALS switched while it plays (HOME knob 3), in fm1-emu STRICT (after build.sh).
# Flah 2026-12-14: "i dont like how adding portals on/off makes it act weird and reset the entire thing. it should be able
# to be toggled on/off simply". PLAY, auto notes on (HOME knob 4), 7 s; portals on; 5 s; portals off; 4 s. Read at three
# moments (the same run, cut at each), slime.c sl_tdbg = {notes in the tank, shapes so far, portals, how open x100}:
#   1. before: notes in the tank, normal space
#   2. 3 s after ON: the same shape (no new one started), notes still in it, portal space, the holes open
#   3. 3 s after OFF: the same shape, notes still in it, normal space, the holes shut
# Sabotage: SLIME_EXTRA=-DSL_SAB_SPACERESET=1 (the knob starts a new shape, the old way): 2 and 3 fail.
#   sh fm1/app/tests/toggle-check.sh
set -eu
HERE0="$(cd "$(dirname "$0")" && pwd)"
FW="${FW:-$HOME/fm1w/slimehedron/fw/normal.fwsc}"
EMU="${EMU:-$HOME/fm1w/fm1-emu}"
O="${OUT:-$HOME/fm1w/slimehedron/out}/toggle"
ELF="${FW%.fwsc}.elf"
R="$HOME/local/root"; export LD_LIBRARY_PATH="$R/usr/lib/x86_64-linux-gnu"
. "$(dirname "$0")/tidy.sh"; tidy "$O"
rm -rf "$O"; mkdir -p "$O"
K="5000:PLAY,5090:PLAY^,5400:HOME,5460:HOME^,5600:e5:1,12000:e4:1,17000:e4:-1"
cd "$EMU"
for cut in 11800 15000 20000; do
  FM1_STRICT=1 FM1_NO_PLAY=1 FM1_DUMPRAM="$O/r$cut.ram" FM1_BENCH_KEYS="$K" ./target/release/fm1-live --fwsc "$FW" --flash-chip uc25hq80 \
    --midi none --shot $cut --lcd-only > "$O/r$cut.log" 2>&1 || tail -20 "$O/r$cut.log" &
done; wait   # (side by side: emulated time; a run that failed leaves no RAM dump, so the read below stops)
T1=$(python3 "$HERE0/ramvar.py" "$ELF" "$O/r11800.ram" sl_tdbg 4)
T2=$(python3 "$HERE0/ramvar.py" "$ELF" "$O/r15000.ram" sl_tdbg 4)
T3=$(python3 "$HERE0/ramvar.py" "$ELF" "$O/r20000.ram" sl_tdbg 4)
python3 - "$T1" "$T2" "$T3" <<'PY'
import sys
a, b, c = ([int(x) for x in s.split()] for s in sys.argv[1:4])
fails = 0
def ok(cond, m):
    global fails
    print(("  PASS  " if cond else "  FAIL  ") + m); fails += 0 if cond else 1
ok(a[0] > 0 and a[2] == 0, f"1. before: {a[0]} notes in the tank, normal space ({a[2]}), {a[1]} shapes so far")
ok(b[1] == a[1] and b[0] > 0 and b[2] == 1 and b[3] > 50, f"2. 3 s after portals on: the same shape ({b[1]} shapes so far), {b[0]} notes, portal space ({b[2]}), the holes {b[3]}% open")
ok(c[1] == a[1] and c[0] > 0 and c[2] == 0 and c[3] == 0, f"3. 3 s after portals off: the same shape ({c[1]}), {c[0]} notes, normal space ({c[2]}), the holes {c[3]}% open")
print("portals switch on and off without a new shape" if not fails else f"{fails} failed"); sys.exit(1 if fails else 0)
PY
