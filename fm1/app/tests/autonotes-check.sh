#!/bin/sh
# SPDX-License-Identifier: LicenseRef-FlahMusic
# Slimehedron for the FM-1: AUTO NOTES on HOME knob 4 (slime.c sl_auto_live), in fm1-emu STRICT (after build.sh).
# PLAY, knob 4 on, no hand for 10 s; then 4 keys; then nothing. Read at three moments (the same run, cut at each):
#   1. before the keys: the auto player has notes in the tank
#   2. half a second after the first key: none of its notes left (they melted: the hand took over), and it waits
#   3. 4 bars after the last key, and a bar for it to drop one: it plays again
#   4. on HOME (the default major, stopped: nothing ringing) the lit keys are exactly the scale's notes
# Sabotage: SLIME_EXTRA=-DSL_SAB_NOWAIT=1 (no 4-bar wait): 2 fails.   sh fm1/app/tests/autonotes-check.sh
set -eu
HERE0="$(cd "$(dirname "$0")" && pwd)"
FW="${FW:-$HOME/fm1w/slimehedron/fw/normal.fwsc}"
EMU="${EMU:-$HOME/fm1w/fm1-emu}"
O="${OUT:-$HOME/fm1w/slimehedron/out}/autonotes"
ELF="${FW%.fwsc}.elf"
R="$HOME/local/root"; export LD_LIBRARY_PATH="$R/usr/lib/x86_64-linux-gnu"
. "$(dirname "$0")/tidy.sh"; tidy "$O"
rm -rf "$O"; mkdir -p "$O"
# 100 bpm (the default 90 here? set it): 4 bars at 90 bpm = 10.7 s
K="5000:PLAY,5090:PLAY^,5400:HOME,5460:HOME^,5600:e5:1,15000:n7,15150:n7^,15400:n9,15550:n9^,15800:n11,15950:n11^,16200:n12,16350:n12^"
cd "$EMU"
for cut in 14800 15600 31500; do
  FM1_STRICT=1 FM1_NO_PLAY=1 FM1_DUMPRAM="$O/r$cut.ram" FM1_BENCH_KEYS="$K" ./target/release/fm1-live --fwsc "$FW" --flash-chip uc25hq80 \
    --midi none --shot $cut --lcd-only > "$O/r$cut.log" 2>&1 || { tail -20 "$O/r$cut.log"; exit 1; }
done
# the keys lit on HOME: stopped, nothing ringing (a ringing note blinks its key, and the auto player rings them)
FM1_STRICT=1 FM1_NO_PLAY=1 FM1_DUMPRAM="$O/leds.ram" FM1_BENCH_KEYS="" ./target/release/fm1-live --fwsc "$FW" --flash-chip uc25hq80   --midi none --shot 6000 --lcd-only > "$O/leds.log" 2>&1 || { tail -20 "$O/leds.log"; exit 1; }
A1=$(python3 "$HERE0/ramvar.py" "$ELF" "$O/r14800.ram" sl_adbg 4)
A2=$(python3 "$HERE0/ramvar.py" "$ELF" "$O/r15600.ram" sl_adbg 4)
A3=$(python3 "$HERE0/ramvar.py" "$ELF" "$O/r31500.ram" sl_adbg 4)
RS=$(python3 "$HERE0/ramvar.py" "$ELF" "$O/leds.ram" sl_root 1)
LEDS=$(grep -o "LEDs lit: \[[^]]*\]" "$O/leds.log" | tail -1)
python3 - "$A1" "$A2" "$A3" "$RS" "$LEDS" <<'PY'
import sys
a1, a2, a3 = ([int(x) for x in s.split()] for s in sys.argv[1:4])
fails = 0
def ok(c, m):
    global fails
    print(("  PASS  " if c else "  FAIL  ") + m); fails += 0 if c else 1
ok(a1[1] > 0 and a1[3] == 1, f"1. no hand for 10 s: the auto player plays ({a1[0]} of its notes in the tank, {a1[1]} at most)")
ok(a2[0] == 0 and a2[2] > 0 and a2[3] == 0, f"2. a key: its notes melted ({a2[2]}), none left ({a2[0]}), and it waits (live {a2[3]})")
ok(a3[3] == 1 and a3[0] > 0, f"3. 4 bars after the last key it plays again ({a3[0]} notes, live {a3[3]})")
import re
root = int(sys.argv[4].split()[0]) & 0xFF
lit = {int(x) - 14 for x in re.findall(r"\d+", sys.argv[5]) if int(x) >= 14}
want = {k for k in range(27) if (53 + k - root) % 12 in (0, 2, 4, 5, 7, 9, 11)}
ok(lit == want, f"4. on HOME the keys of the scale are lit (major on {root % 12}: {len(lit)} lit, {len(want)} in the scale, {len(lit ^ want)} wrong)")
print("auto notes: they wait while you play" if not fails else f"{fails} failed"); sys.exit(1 if fails else 0)
PY
