#!/bin/sh
# SPDX-License-Identifier: LicenseRef-FlahMusic
# Slimehedron for the FM-1: THE ARP ON THE MELODY (slime.c sl_arp_step), on the host bench (after build-bench.sh): 32 bars at
# 100 bpm in C major, the pop rhythm, the arp at 1/16 over 2 octaves:
#   1. held keys (C E G): every arp note is one of them (any octave); 0 outside
#   2. HOLD: the keys let go after HOLD, the arp plays them on
#   3. by itself (no key): on the beats only the chord's notes; on the steps between a 9th or a passing note 15..40% of
#      the time; the last note before a chord change within 2 semitones of a note of the next chord, 80%+
#   4. the band's chords play as written with the arp on (as many stabs as with it off)
#   sh fm1/app/tests/arp-check.sh   (sabotaged 2026-12-01, each red: SLIME_EXTRA=-DSL_SAB_ARPCHORD=1, the old arp on the
#   chords' notes: 1; -DSL_SAB_ARPDUMB=1, no thought behind the notes: 3)
OUT="${OUT:-$HOME/fm1w/slimehedron/out}"; B="$HOME/fm1w/slimehedron/bench"
. "$(dirname "$0")/tidy.sh"; tidy "$OUT/arp.wav"
KEYS=$(( (1 << 7) | (1 << 11) | (1 << 14) ))   # C4 E4 G4 (F3 + 7, + 11, + 14)
SL_KIT=pop SL_HLOG="$OUT/arp-off.txt" "$B" song "$OUT/arp.wav" 32 major 6 100 7 1 KALIMBA > /dev/null
SL_KIT=pop SL_ARP=0:3:2:60 SL_ARPKEYS=$KEYS SL_HLOG="$OUT/arp-held.txt" "$B" song "$OUT/arp.wav" 32 major 6 100 7 1 KALIMBA > /dev/null
SL_KIT=pop SL_ARP=0:3:2:60 SL_ARPKEYS=$KEYS SL_ARPHOLD=1 SL_HLOG="$OUT/arp-hold.txt" "$B" song "$OUT/arp.wav" 32 major 6 100 7 1 KALIMBA > /dev/null
SL_KIT=pop SL_ARP=0:3:2:60 SL_HLOG="$OUT/arp-idle.txt" "$B" song "$OUT/arp.wav" 32 major 6 100 7 1 KALIMBA > /dev/null
python3 - "$OUT" "$KEYS" <<'EOF'
import sys
out, keys = sys.argv[1], int(sys.argv[2])
def L(n): return open(f"{out}/arp-{n}.txt").read().splitlines()
fails = 0
def ok(c, m):
    global fails
    print(("  PASS  " if c else "  FAIL  ") + m); fails += 0 if c else 1
def bars(lines):   # bar -> (chord degree, root midi)
    r = {}
    for l in lines:
        if l.startswith("B "): x = l.split(); r[int(x[1])] = (int(x[2]), int(x[3]))
    return r
def ar(lines): return [l.split() for l in lines if l.startswith("AR ")]
held = L("held"); root = list(bars(held).values())[0][1]
want = {(53 + k - root) % 12 for k in range(27) if (keys >> k) & 1}
A = ar(held); pcs = [round(float(x[6]) / 100) % 12 for x in A]
ok(len(A) > 200 and all(p in want for p in pcs), f"1. held C E G: {len(A)} arp notes, {len([p for p in pcs if p not in want])} outside the held notes")
H = ar(L("hold")); hp = [round(float(x[6]) / 100) % 12 for x in H]
ok(len(H) > 200 and all(p in want for p in hp), f"2. HOLD: the keys let go, the arp plays on ({len(H)} notes, all held ones)")
idle = L("idle"); bb = bars(idle); A = ar(idle)
MAJ = [0, 2, 4, 5, 7, 9, 11]
def chord(bar):   # the chord's notes in C major, from its degree: root third fifth seventh (an AR line's bar is the band's
    d = bb.get(bar - 1, (0, 0))[0] % 7      # bars played: its B line, logged at the bar's start, carries bar - 1)
    return {MAJ[(d + k) % 7] for k in (0, 2, 4, 6)}
strong = [x for x in A if x[4] == "1" and x[5] == "0"]
sin = [x for x in strong if round(float(x[6]) / 100) % 12 in chord(int(x[1]))]
ok(len(strong) > 50 and len(sin) == len(strong), f"3. by itself: on the beats only the chord's notes ({len(sin)} of {len(strong)})")
weak = [x for x in A if x[4] == "0" and x[5] in ("0", "1", "2")]
tens = [x for x in weak if x[5] in ("1", "2")]
fr = len(tens) / max(1, len(weak))
ok(0.15 <= fr <= 0.40, f"3. by itself: a 9th or a passing note on {100 * fr:.0f}% of the steps between ({len(tens)} of {len(weak)})")
lead = [x for x in A if x[5] == "3"]
def near(x):
    nxt = chord(int(x[1]) + 1); p = round(float(x[6]) / 100) % 12
    return min(min((p - c) % 12, (c - p) % 12) for c in nxt) <= 2
good = len([x for x in lead if near(x)])
ok(len(lead) >= 4 and good >= 0.8 * len(lead), f"3. by itself: before a chord change it leads into the next chord ({good} of {len(lead)} within 2 semitones)")
qc_off = len([l for l in L("off") if l.startswith("QC ")]); qc_on = len([l for l in idle if l.startswith("QC ")])
ok(qc_off > 100 and abs(qc_on - qc_off) <= 0.05 * qc_off, f"4. the band's chords play as written with the arp on ({qc_on} stabs, {qc_off} with it off)")
print("arp: the melody's, held, held on, and thought through by itself" if not fails else f"{fails} failed"); sys.exit(1 if fails else 0)
EOF
