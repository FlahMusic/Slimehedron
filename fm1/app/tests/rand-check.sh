#!/bin/sh
# SPDX-License-Identifier: LicenseRef-FlahMusic
# Slimehedron for the FM-1: RANDOMIZE (LFO; slime.c sl_rnd), on the host bench (after build-bench.sh): 64 bars at 100 bpm,
# five rhythms, each amount alone at full against the same seed with randomize off:
#   1. at 0 every amount changes nothing: randomize on at 0:0:0:0 plays the same notes at the same times as off
#   2. DRUMS: the backbone stays (EVERY kick, every main snare, the crash: all there, on their notes, on time, velocity
#      within 5; Flah: "isnt removing key components like bass drum and main snare placement"); weak hits move within a player's touch (velocity +-18, -3..+9 ms); some dropped (off-16ths
#      only, at most a fifth of them), some played on their kin, a few ghost notes
#   3. HANDS: bass and chords within 12 ms and 20 velocity of as written, and really spread (not all on the grid)
#   4. CHORDS: a voice moves only by an octave (an inversion), an added 9th is a whole step over the chord's root
#   5. SHAPES: walls open now and then (the tank's own limits)
#   sh fm1/app/tests/rand-check.sh        (sabotage: BENCH_FLAGS=-DSL_SAB_BACKBONE=1 sh fm1/app/tests/build-bench.sh, then this: red)
# Sabotaged 2026-12-01, each red: SL_SAB_BACKBONE (the strong beats unprotected: 2 on all five), SL_SAB_LEAK (randomness
# with every amount at 0: 2 and 3), SL_SAB_HANDMS=30.0f (the bass a player 30 ms off: 3).
OUT="${OUT:-$HOME/fm1w/slimehedron/out}"; B="$HOME/fm1w/slimehedron/bench"; FAILS=0
. "$(dirname "$0")/tidy.sh"; tidy "$OUT/rand.wav"
for kit in pop rock jazz samba disco; do
  for r in off 0:0:0:0 0:0:100:0 0:100:0:0 0:0:0:100 100:0:0:0; do
    if [ "$r" = off ]; then SL_KIT=$kit SL_HLOG="$OUT/rand-$kit-$r.txt" "$B" song "$OUT/rand.wav" 64 major 6 100 7 1 KALIMBA > /dev/null
    else SL_RAND=$r SL_KIT=$kit SL_HLOG="$OUT/rand-$kit-$r.txt" "$B" song "$OUT/rand.wav" 64 major 6 100 7 1 KALIMBA > /dev/null; fi
  done
  python3 - "$OUT" "$kit" "${SAB:-}" <<'EOF' || FAILS=$((FAILS + 1))
import sys, statistics as st
out, kit, sab = sys.argv[1], sys.argv[2], sys.argv[3]
def L(r): return open(f"{out}/rand-{kit}-{r}.txt").read().splitlines()
fails = 0
def ok(c, m):
    global fails
    print(("  PASS  " if c else "  FAIL  ") + f"[{kit}] " + m); fails += 0 if c else 1
def played(lines): return [l for l in lines if l[:2] in ("N ", "D ")]
off, zero = L("off"), L("0:0:0:0")
ok(played(off) == played(zero) and len(played(off)) > 500, f"1. randomize on at 0 plays exactly what off plays ({len(played(off))} notes)")
def strong(note, vel):   # every kick, every main snare (velocity 60+), the crash (slime.c sl_drum_strong)
    return note in (35, 36) or (note in (38, 40) and vel >= 60) or note in (49, 57)
D = [l.split() for l in L("0:0:100:0") if l.startswith("QD ")]
D0 = [l.split() for l in off if l.startswith("QD ")]
sb = [(int(x[1]), int(x[2]), int(x[3])) for x in D0 if strong(int(x[3]), int(x[5]))]
sr = [x for x in D if strong(int(x[3]), int(x[5]))]
sr_ok = all(x[3] == x[4] and abs(int(x[6]) - int(x[5])) <= 5 and abs(float(x[8]) - float(x[7])) < 0.01 for x in sr)
kicks0 = len([x for x in D0 if int(x[3]) in (35, 36)]); kicks = len([x for x in D if int(x[4]) in (35, 36)])
ok(len(sr) == len(sb) and sr_ok and kicks == kicks0, f"2. drums: every kick and main snare is there, on its note and on time ({len(sr)} of {len(sb)} backbone hits, {kicks} of {kicks0} kicks)")
wk = [x for x in D if not strong(int(x[3]), int(x[5]))]
dv = [int(x[6]) - int(x[5]) for x in wk]; dn = [float(x[8]) - float(x[7]) for x in wk]
ok(wk and max(map(abs, dv)) <= 18 and min(dn) >= -3.01 and max(dn) <= 9.01 and st.pstdev(dn) > 1.0,
   f"2. drums: weak hits within a player's touch (velocity {min(dv)}..{max(dv)}, timing {min(dn):.1f}..{max(dn):.1f} ms)")
X = [l.split() for l in L("0:0:100:0") if l.startswith("QX ")]
odd = len([x for x in wk if int(x[2]) % 2]) + len(X)
# about 1 in 9 is dropped, so under 30 of them none dropped proves nothing (our own jazz beat, 2026-12-29, has 10 in 64 bars;
# disco and samba have hundreds and must show some)
ok((X or odd < 30) and all(int(x[2]) % 2 for x in X) and len(X) <= max(2, 0.2 * odd), f"2. drums: weak off-16ths dropped now and then ({len(X)} of {odd}), never a beat")
sw = len([x for x in wk if x[3] != x[4]]); G = len([l for l in L("0:0:100:0") if l.startswith("QG ")])
ok(sw > 0 and G > 0, f"2. drums: hits played on their kin ({sw}) and ghost notes ({G})")
def q(lines, tag, iv, inn): return [(int(x[iv[0]]), int(x[iv[1]]), float(x[inn[0]]), float(x[inn[1]])) for x in (l.split() for l in lines if l.startswith(tag + " "))]
H = q(L("0:100:0:0"), "QB", (3, 4), (5, 6)) + q(L("0:100:0:0"), "QC", (5, 6), (7, 8))
hv = [b - a for a, b, _, _ in H]; hn = [d - c for _, _, c, d in H]
ok(H and max(map(abs, hv)) <= 20 and max(map(abs, hn)) <= 12.01 and st.pstdev(hn) > 2.0,
   f"3. hands: bass and chords within 12 ms ({min(hn):.1f}..{max(hn):.1f}) and 20 velocity ({min(hv)}..{max(hv)}), spread {st.pstdev(hn):.1f} ms")
C = [l.split() for l in L("0:0:0:100") if l.startswith("QC ")]
moves = [float(x[4]) - float(x[3]) for x in C]
N9 = [l.split() for l in L("0:0:0:100") if l.startswith("Q9 ")]
ok(C and all(m in (0.0, 1200.0, -1200.0) for m in moves) and any(m != 0 for m in moves) and all(150 < float(x[4]) - float(x[3]) < 250 for x in N9),
   f"4. chords: voices move only by an octave ({len([m for m in moves if m])} inversions), 9ths a whole step over the root ({len(N9)})")
W = [l for l in L("100:0:0:0") if l.startswith("QW ")]
ok(len(W) > 0, f"5. shapes: walls open now and then ({len(W)} in 64 bars)")
sys.exit(1 if fails else 0)
EOF
done
[ "$FAILS" = 0 ] && echo "randomize: musical, never the backbone, nothing at 0" || { echo "randomize: $FAILS rhythm(s) failed"; exit 1; }
