#!/bin/sh
# SPDX-License-Identifier: LicenseRef-FlahMusic
# Slimehedron for the FM-1: THE WILD BUILD (ADR 0025, -DSL_WILD), in fm1-emu STRICT, next to the normal one.
# After: sh fm1/app/build.sh && sh fm1/app/build.sh wild
#   sh fm1/app/tests/wild-check.sh     -> ~/fm1w/out/wild/sheet.png (top: normal, bottom: WILD, the same keys)
#   1. the normal build has none of it (no sw_ symbol in it)
#   2. both play 34 s: the WILD one misses no audio deadline the normal one does not, and its worst 5 s window is 30 fps or more
#   3. walls struck throw sparks, the water moves, the band's parts reach their minis
#   4. a MIDI note rings until its note-off; the pedal holds it on; letting go ends it; a panel key holds the same way
#   5. the pitch wheel bends the melody
#   6. HOME four times: the bend knobs make a shape, and the shape knob ends it
#   7. a part muted on the mixer: its mini goes faint
set -eu
HERE0="$(cd "$(dirname "$0")" && pwd)"
N="${N:-$HOME/fm1w/slimehedron/fw-checked/normal.fwsc}"; W="${W:-$HOME/fm1w/slimehedron/fw-checked/wild.fwsc}"
EMU="${EMU:-$HOME/fm1w/fm1-emu}"; O="${OUT:-$HOME/fm1w/slimehedron/out}/wild"
R="$HOME/local/root"; export LD_LIBRARY_PATH="$R/usr/lib/x86_64-linux-gnu"
. "$(dirname "$0")/tidy.sh"; tidy "$O"
rm -rf "$O"; mkdir -p "$O"; cd "$EMU"
run() {   # NAME FW KEYS MS [MORE]
  FM1_STRICT=1 FM1_NO_PLAY=1 FM1_DUMPRAM="$O/$1.ram" FM1_BENCH_KEYS="$3" ./target/release/fm1-live --fwsc "$2" --flash-chip uc25hq80 --midi none --shot "$4" --lcd-only ${5:+--record "$O/$1"} > "$O/$1.log" 2>&1 || tail -5 "$O/$1.log"; }
P="4300:PLAY,4390:PLAY^"; K="$P,5160:HOME,5220:HOME^,5300:SCL,5360:SCL^,5500:e2:120,5800:HOME,5860:HOME^,6000:e5:1"
run norm "$N" "$K" 34000 rec & run wild "$W" "$K" 34000 rec &
run held "$W" "5000:m903c64" 7000 & run let "$W" "5000:m903c64,5400:m803c00" 7000 &
run ped "$W" "4900:mb0407f,5000:m903c64,5400:m803c00" 7000 & run pedup "$W" "4900:mb0407f,5000:m903c64,5400:m803c00,6000:mb04000" 7000 &
run key "$W" "5000:n7" 7000 & run keyup "$W" "5000:n7,5400:n7^" 7000 & run wheel "$W" "5000:me07f7f" 5600 &
H="4500:HOME,4560:HOME^,4700:HOME,4760:HOME^,4900:HOME,4960:HOME^"
run bend "$W" "$P,$H,5200:e2:-2,5400:e3:6,5600:e4:5,5800:e5:4" 9000 rec & run unbend "$W" "$P,$H,5200:e3:6,5600:HOME,5660:HOME^,6000:e5:1" 8000 &
run mute "$W" "$P,5000:GLO,5060:GLO^,5300:n0,5360:n0^" 7000 rec & wait
python3 - "$O" "$N" "$W" <<'PY'
import os, re, struct, subprocess, sys
from PIL import Image
O, N, W = sys.argv[1:4]; fails = 0
def syms(fw):
    t = subprocess.run([os.path.expanduser("~/.jieli/toolchain/common/bin/objdump"), "-t", fw[:-5] + ".elf"], capture_output=True, text=True).stdout
    return {p[-1]: int(p[0], 16) for p in (l.split() for l in t.splitlines()) if len(p) > 3 and re.fullmatch("[0-9a-f]+", p[0])}
SN, SW = syms(N), syms(W)
def ok(c, m):
    global fails
    print(("  PASS  " if c else "  FAIL  ") + m); fails += not c
def rd(run, v, f, S=SW):
    d = open(f"{O}/{run}.ram", "rb").read(); a = S[v] - 0x1C00000; return struct.unpack_from("<" + f, d, a)
ok(not [s for s in SN if s.startswith("sw_")] and any(s.startswith("sw_") for s in SW), "1. the normal build has none of it")
def perf(run, S):
    a, b, c, d = rd(run, "sl_dbg", "4I", S); return dict(worst=a >> 16, audio=b & 0xFFFF, late=b >> 16, notes=d & 255, fps=((d >> 8) & 0xFFF) / 10)
n, w = perf("norm", SN), perf("wild", SW); print("  normal", n, "\n  WILD  ", w)
ok(w["late"] <= max(1, n["late"]) and w["notes"] <= n["notes"] and w["fps"] >= 30 and w["audio"] < 0.95 * 5805, f"2. it keeps time: worst 5 s {w['fps']} fps (normal {n['fps']}), audio {100 * w['audio'] // 5805}% of its deadline")
parts = rd("wild", "sw_part_ms", "4I"); water = max(abs(x) for x in rd("wild", "sw_h", "61f"))
ok(rd("wild", "sw_hits", "I")[0] > 20 and all(parts) and water > 0.05, f"3. {rd('wild', 'sw_hits', 'I')[0]} wall hits, every part heard, the water moving ({water:.2f} px)")
def tags(run):
    d = open(f"{O}/{run}.ram", "rb").read(); a = SW["sl_off_q"] - 0x1C00000; return [struct.unpack_from("<I", d, a + 16 * i + 12)[0] for i in range(64) if d[a + 16 * i]]
r = {k: len([t for t in tags(k) if t & 0x80000000]) for k in ("held", "let", "ped", "pedup", "key", "keyup")}
ok(r == dict(held=1, let=0, ped=1, pedup=0, key=1, keyup=0), f"4. held notes: {r}")
mb = [x for x in rd("wheel", "sw_bend", "I")]; ok(mb[0] == 16383, f"5. the pitch wheel reaches the melody ({mb[0]})")
code, walls = rd("bend", "sl_shard_now", "I")[0], rd("bend", "sl_walls", "B")[0]
ok(code >> 31 and walls == 4 and (code & 31, code >> 5 & 31, code >> 10 & 31) == (28, 26, 24), f"6. the bend knobs: {walls} corners, {code & 31, code >> 5 & 31, code >> 10 & 31}")
ok(rd("unbend", "sw_bent", "B")[0] == 0 and not rd("unbend", "sl_shard_now", "I")[0] >> 31, "6. the shape knob ends it")
ok(rd("mute", "sw_mini_off", "4B") == (1, 0, 0, 0), f"7. the melody muted: its mini faint {rd('mute', 'sw_mini_off', '4B')}")
sheet = Image.new("RGB", (240 * 7, 480), "white")
for y, run in enumerate(("norm", "wild")):
    fs = sorted(f for f in os.listdir(f"{O}/{run}") if f.endswith(".ppm"))
    for i, q in enumerate((0.3, 0.5, 0.7, 0.85, 0.98)): sheet.paste(Image.open(f"{O}/{run}/{fs[int(q * (len(fs) - 1))]}").convert("RGB"), (240 * i, 240 * y))
for y, run in enumerate(("bend", "mute")):
    fs = sorted(f for f in os.listdir(f"{O}/{run}") if f.endswith(".ppm"))
    for i, q in enumerate((0.72, 0.98)): sheet.paste(Image.open(f"{O}/{run}/{fs[int(q * (len(fs) - 1))]}").convert("RGB"), (240 * (5 + i), 240 * y))
sheet.save(O + "/sheet.png"); print(str(fails) + " FAILURE(S)" if fails else "the WILD build works"); sys.exit(fails != 0)
PY
