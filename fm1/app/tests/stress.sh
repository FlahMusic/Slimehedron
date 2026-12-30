#!/bin/sh
# SPDX-License-Identifier: LicenseRef-FlahMusic
# Slimehedron for the FM-1: the device pushed as hard as a person can (host/stress.py: tempo 200, the arp at 1/16
# triplets over 3 octaves, the dodecagon with portals and spin, every part's effect at full, a minute of 4-note chords
# every 120 ms), in fm1-emu STRICT. After build.sh.
#   sh fm1/app/tests/stress.sh      -> ~/fm1w/out/stress/: sheet.png (the screen over the run) and the numbers:
#   PASS when no audio deadline is missed after the boot's one, no note is late, the audio's worst half stays under 95%
#   of its deadline, and no 5 s window drops under 20 fps. Measured 2026-11-30 (the first run): audio 84..92%, 0 missed,
#   0 late; the frames 13.4 fps at worst, 47 without the mashing, 24 without the effects, 19.5 without the arp (STRESS_SKIP=
#   keys / fx / arp). 2026-12-01, the goo gone from the FM-1 (SH_GOO_NONE): 36.3 fps at worst, audio 82%; the next build
#   (randomize added, off in this run) 26.3 twice, audio 89%, with no change on this run's path found: suspected the
#   strict mode's flash-cache timing moving with the code's layout (not chased). The guard is 20, over the goo build's
#   13.4 (it fails). Audio comes first, the screen gets the rest.
#   2026-12-15: the layout suspicion confirmed (FM1_TPROF: the flash cache's misses by line): the sound's code and
#   tables refetched every block. With the voices and tables in RAM: 51.9 fps at worst, audio 82%.
#   2026-12-29, our own engine (sound.c): 97% from the flash, so it went to RAM too (SY_HOT): 85%, 51 fps at worst.
set -eu
HERE0="$(cd "$(dirname "$0")" && pwd)"
HERE="$(cd "$(dirname "$0")" && pwd)"
FW="${FW:-$HOME/fm1w/slimehedron/fw/normal.fwsc}"
EMU="${EMU:-$HOME/fm1w/fm1-emu}"
O="${OUT:-$HOME/fm1w/slimehedron/out}/stress"
TC="${JIELI_TOOLCHAIN:-$HOME/.jieli/toolchain}"
R="$HOME/local/root"; export LD_LIBRARY_PATH="$R/usr/lib/x86_64-linux-gnu"
ELF="${FW%.fwsc}.elf"
A="$("$TC/common/bin/objdump" -t "$ELF" | awk '$NF=="sl_dbg"{print $1}')"
. "$(dirname "$0")/tidy.sh"; tidy "$O"
rm -rf "$O"; mkdir -p "$O"
END=$(STRESS_SKIP="${STRESS_SKIP:-}" python3 "$HERE/host/stress.py" keys "$O/keys.txt" | awk '$1=="END"{print $2}')
cd "$EMU"
FM1_STRICT=1 FM1_NO_PLAY=1 FM1_DUMP="$A" FM1_BENCH_KEYS="@$O/keys.txt" ./target/release/fm1-live --fwsc "$FW" --flash-chip uc25hq80 \
  --midi none --shot "$END" --lcd-only --record "$O/rec" > "$O/run.log" 2>&1 || { tail -20 "$O/run.log"; exit 1; }
python3 - "$O" "${MINFPS:-20}" <<'EOF'
import os, re, sys
import numpy as np
from PIL import Image
o, minfps = sys.argv[1], float(sys.argv[2])
log = open(o + "/run.log").read()
d = re.search(r"dump 0x[0-9a-f]+: ([0-9a-f]+) ([0-9a-f]+) ([0-9a-f]+) ([0-9a-f]+)", log)
w = [int(x, 16) for x in d.groups()] if d else [0, 0, 0, 0]
frames, wf, amax, missed, nlate, fmin = w[0] & 0xFFFF, w[0] >> 16, w[1] & 0xFFFF, w[1] >> 16, w[3] & 0xFF, ((w[3] >> 8) & 0xFFF) / 10
faults = [ln for ln in log.splitlines() if "fault" in ln or "halt" in ln or "crash" in ln]
a = np.frombuffer(open(o + "/rec/audio.raw", "rb").read(), "<i2").reshape(-1, 2) / 32768
pk = 20 * np.log10(np.abs(a).max() + 1e-12)
fs = sorted(f for f in os.listdir(o + "/rec") if f.endswith(".ppm"))
pick = [fs[int(i * (len(fs) - 1) / 5)] for i in range(6)]
sheet = Image.new("RGB", (240 * 6, 240))
for i, f in enumerate(pick): sheet.paste(Image.open(o + "/rec/" + f).convert("RGB"), (240 * i, 0))
sheet.save(o + "/sheet.png")
print(f"frames {frames}, worst frame {wf} ms; audio worst half {amax} us of 5805 ({100 * amax / 5805:.0f}%); "
      f"deadlines missed {missed} (the boot's 1 allowed); notes late {nlate}; worst 5 s window {fmin} fps; peak {pk:.1f} dBFS")
bad = []
if faults: bad.append("faults: " + "; ".join(faults[:3]))
if missed > 1: bad.append(f"{missed - 1} audio deadlines missed after the boot")
if nlate: bad.append(f"{nlate} notes late")
if fmin < minfps: bad.append(f"worst 5 s window {fmin} fps < {minfps}")
if amax > 0.95 * 5805: bad.append(f"audio worst half {100 * amax / 5805:.0f}% of its deadline (>= 95%)")
if pk > -1.2: bad.append(f"peak {pk:.1f} dBFS over the limiter's -1.3")   # sound.c sy_block: 0.86 of full scale
print("  " + ("FAIL  " + " | ".join(bad) if bad else "PASS  pushed to the top, it keeps time") + "\nsheet: " + o + "/sheet.png")
sys.exit(1 if bad else 0)
EOF
