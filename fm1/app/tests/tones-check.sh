#!/bin/sh
# SPDX-License-Identifier: LicenseRef-FlahMusic
# Slimehedron for the FM-1: the "six tones" sound (spec 2026-12-30, idea 6), one dry note held 40 s on three pitches: the odd tones are
# on the left and the even ones on the right (20 dB or more), the note itself is on both, and every tone wobbles at its own speed.
#   sh fm1/app/tests/tones-check.sh          after build-bench.sh   (SND=4, a one-signal sound, must go red)
set -eu
B="${BENCH:-$HOME/fm1w/slimehedron/bench}"
for n in 48 60 72; do "$B" held 0 "${SND:-13}" $n 40 | python3 -c '
import sys, numpy as np
note = int(sys.argv[1]); FS = 44100; WS = [0.62, 1.0, 1.71, 0.79, 1.37, 2.23]
a = np.frombuffer(sys.stdin.buffer.read(), "<f4").reshape(-1, 2)[2 * FS:]; f = 440 * 2 ** ((note - 69) / 12); t = np.arange(len(a)) / FS; bad = []; side = []; speed = []
H = 2205; win = np.hanning(H)
for k in range(1, 7):
    e = []
    for c in (0, 1):                      # the tone brought down to 0 Hz, 20 looks a second
        z = a[:, c] * np.exp(-2j * np.pi * f * k * t); e.append(np.abs(z[: len(z) // H * H].reshape(-1, H) @ win) / win.sum() * 2)
    l, r = (float(np.sqrt((x ** 2).mean())) + 1e-9 for x in e); d = 20 * np.log10(l / r); side.append(d)
    if k == 1 and abs(d) > 1: bad.append(f"tone 1 leans {d:.1f} dB")
    if k > 1 and (d if k % 2 else -d) < 20: bad.append(f"tone {k} is {d:.1f} dB left over right")
    x = np.log(max(e, key=lambda v: v.sum()) + 1e-9); x -= np.polyval(np.polyfit(np.arange(len(x)), x, 2), np.arange(len(x)))
    X = np.abs(np.fft.rfft(x * np.hanning(len(x)), 1 << 16)); hz = float(np.argmax(X) * FS / H / (1 << 16)); speed.append(hz)
    if abs(hz - 0.9 * WS[k - 1]) > 0.05: bad.append(f"tone {k} wobbles at {hz:.2f} Hz, not {0.9 * WS[k - 1]:.2f}")
print(f"note {note}: left over right, dB", " ".join(f"{d:.0f}" for d in side), "| wobble, Hz", " ".join(f"{h:.2f}" for h in speed), "| " + ("FAIL  " + "; ".join(bad) if bad else "PASS"))
sys.exit(1 if bad else 0)' $n; done
