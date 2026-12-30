#!/bin/sh
# SPDX-License-Identifier: LicenseRef-FlahMusic
# Slimehedron for the FM-1: NO CUT TEXT (Flah 2026-12-01: "all the ones more than 1-2 words get cut off and look so
# unprofessional"). In fm1-emu STRICT (after build.sh), one run a page, side by side (13, ~12 min): the page's every
# view (the CHORDS page twice round: its slots exist the second time), every one of its four knobs turned all the way
# down and all the way up, a click every 45 ms; the HOME run also turns the three sound knobs through every sound; the
# MIXER run presses its mute and solo keys; one run plays and steps the scale (and a sharp key) through all 52 on SONG,
# back at the tank 1.8 s each, so the top line shows the key, the scale and the chord. Then reads slime_ui.c's sl_cut_n
# and sl_cut (the distinct lines the screen had to cut, or that ran past 232 px; 16 kept) from RAM: anything but 0 fails.
# Sabotaged 2026-12-02: SLIME_EXTRA=-DSL_SAB_TEXTW=120 (the top line's room halved): 3 runs red; the build before the
# fixes: chords (5 lines) and drums (1) red.     sh fm1/app/tests/text-check.sh
set -eu
HERE0="$(cd "$(dirname "$0")" && pwd)"
FW="${FW:-$HOME/fm1w/slimehedron/fw/normal.fwsc}"
EMU="${EMU:-$HOME/fm1w/fm1-emu}"
O="${OUT:-$HOME/fm1w/slimehedron/out}/text"
ELF="${FW%.fwsc}.elf"
R="$HOME/local/root"; export LD_LIBRARY_PATH="$R/usr/lib/x86_64-linux-gnu"
. "$(dirname "$0")/tidy.sh"; tidy "$O"
rm -rf "$O"; mkdir -p "$O"
python3 - "$O" <<'EOF'
import sys
O = sys.argv[1]
def white(k): return (53 + k) % 12 in (0, 2, 4, 5, 7, 9, 11)
WK = [k for k in range(27) if white(k)]
def run(name, btn, views, sounds=False, mixkeys=False):
    ev, t = [], 4500
    def press(b):
        nonlocal t; ev.append(f"{t}:{b}"); ev.append(f"{t + 60}:{b}^"); t += 500
    def sweep(e, n):
        nonlocal t
        for d, c in ((-1, n), (1, 2 * n)):
            for _ in range(c): ev.append(f"{t}:e{e}:{d}"); t += 45
        t += 300
    if sounds:
        for e in (0, 1, 6): sweep(e, 16)
    for _ in range(2 if btn == "EDIT" else 1):
        for v in range(views):
            press(btn)                                 # (HOME: advanced, then vibes)
            for e in (2, 3, 4, 5): sweep(e, 56 if (btn, v, e) == ("SCL", 0, 4) else 30)
            if mixkeys and v == 0:
                for k in WK[:8] + WK[:8]: ev.append(f"{t}:n{k}"); ev.append(f"{t + 80}:n{k}^"); t += 400
    open(f"{O}/{name}.keys", "w").write(",".join(ev)); open(f"{O}/{name}.ms", "w").write(str(t + 1500))
import os
run("home", "HOME", int(os.environ.get("HOMEVIEWS", 3)), sounds=True)   # (advanced, learn, vibes; the WILD build has a fourth, bend: HOMEVIEWS=4)
run("song", "SCL", 2); run("mix", "GLO", 4, mixkeys=True); run("fx", "FX", 5); run("sound", "ENV", 3)
run("chords", "EDIT", 2); run("drums", "SEQ", 2); run("midi", "SAVE", 2); run("arp", "ARP", 1); run("rand", "LFO", 1); run("proj", "REC", 1)
# the top line playing: key c#, then every scale, back at the tank for 1.8 s each
ev, t = ["4300:PLAY", "4390:PLAY^", "4600:SCL", "4660:SCL^", "4900:e3:1", "5000:HOME", "5060:HOME^"], 7000
for i in range(53):
    ev += [f"{t}:SCL", f"{t + 60}:SCL^", f"{t + 300}:e4:1", f"{t + 500}:HOME", f"{t + 560}:HOME^"]; t += 2400
open(f"{O}/status.keys", "w").write(",".join(ev))
# learn: each lesson, each set of names; listen, press every key till a miss is shown and past it
ev2, t2 = ["4400:HOME", "4460:HOME^", "4700:HOME", "4760:HOME^"], 5200
for s in (0, 26):                                      # (the pentatonic; a scale between the keys)
    if s: ev2 += [f"{t2 + 45 * i}:e4:1" for i in range(s)]; t2 += 45 * s + 300
    for L in range(4):
        for r in range(4):
            ev2 += [f"{t2}:PLAY", f"{t2 + 60}:PLAY^"]; t2 += 3400
            for k in (2, 3, 9, 14): ev2 += [f"{t2}:n{k}", f"{t2 + 80}:n{k}^"]; t2 += 250
            t2 += 4200; ev2 += [f"{t2 + 90 * k}:n{k}" for k in range(0, 24)] + [f"{t2 + 90 * k + 50}:n{k}^" for k in range(0, 24)]; t2 += 2400
            ev2.append(f"{t2}:e3:1"); t2 += 200
        ev2.append(f"{t2}:e2:1"); t2 += 1700
open(f"{O}/learn.keys", "w").write(",".join(ev2)); open(f"{O}/learn.ms", "w").write(str(t2 + 500)); open(f"{O}/status.ms", "w").write(str(t + 500))
EOF
cd "$EMU"
for f in "$O"/*.keys; do
  n=$(basename "$f" .keys)
  ( FM1_STRICT=1 FM1_NO_PLAY=1 FM1_DUMPRAM="$O/$n.ram" FM1_BENCH_KEYS="@$f" ./target/release/fm1-live --fwsc "$FW" --flash-chip uc25hq80 \
      --midi none --shot "$(cat "$O/$n.ms")" --lcd-only > "$O/$n.log" 2>&1 || echo "EMU FAILED" >> "$O/$n.log" ) &
done
wait
python3 - "$O" "$ELF" <<'EOF'
import os, sys, struct, subprocess, glob
O, elf = sys.argv[1:3]
sym = {}
for ln in subprocess.run([os.path.expanduser("~/.jieli/toolchain/common/bin/objdump"), "-t", elf], capture_output=True, text=True).stdout.splitlines():
    p = ln.split()
    if p and p[-1] in ("sl_cut_n", "sl_cut"): sym[p[-1]] = int(p[0], 16)
fails = 0
for ram in sorted(glob.glob(O + "/*.ram")):
    n = os.path.basename(ram)[:-4]
    log = open(O + "/" + n + ".log").read()
    d = open(ram, "rb").read()
    cut = struct.unpack("<I", d[sym["sl_cut_n"] - 0x1C00000:][:4])[0]
    raw = d[sym["sl_cut"] - 0x1C00000:][:16 * 28]
    lines = [raw[i * 28:(i + 1) * 28].split(b"\0")[0].decode("latin-1") for i in range(min(cut, 16))]
    ok = cut == 0 and "EMU FAILED" not in log
    fails += not ok
    print(("  PASS  " if ok else "  FAIL  ") + f"[{n}] {cut} lines cut" + (": " + " | ".join(repr(l) for l in lines) if lines else "") + ("  (the emulator failed)" if "EMU FAILED" in log else ""))
missing = 13 - len(glob.glob(O + "/*.ram"))
if missing: print(f"  FAIL  {missing} runs left no RAM"); fails += 1
print("text: nothing on the screen is cut" if not fails else f"{fails} FAILED"); sys.exit(1 if fails else 0)
EOF
