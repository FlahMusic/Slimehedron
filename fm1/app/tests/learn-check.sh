#!/bin/sh
# SPDX-License-Identifier: LicenseRef-FlahMusic
# Slimehedron for the FM-1: LEARN, HOME's third set of knobs (ADR 0018; slime.c LEARN, slime_ui.c sl_lrn_line), in fm1-emu
# STRICT (after build.sh). Two rounds: the first plays each question and reads its answer from RAM, the second (the
# same keys, so the same question: the emulator repeats itself) presses it, or misses it first. ~1 min, side by side.
#   1. each lesson, right: the question asked, the keys that answer it, one counted, a new question waiting for PLAY
#   2. each lesson, a miss: it plays again and shows (state 3); the right keys then go on, and it is not counted
#   3. a key before listening is not an answer
#   4. knob 3: a scale between the keys (rast), answered; the band's own scale and tempo stay as they were
#   5. every note a lesson can ask for, in all 52 scales, has a key that says it (the scales read from the source, the snap as slime.c does it)
#   6. HOME again: vibes, PLAY plays the band
# Sabotage: SLIME_EXTRA=-DSL_SAB_NOTEACH=1 (2 fails), -DSL_SAB_ANYKEY=1 (2 fails), -DSL_SAB_NOADV=1 (1 fails).
#   sh fm1/app/tests/learn-check.sh
set -eu
HERE0="$(cd "$(dirname "$0")" && pwd)"
FW="${FW:-$HOME/fm1w/slimehedron/fw/normal.fwsc}"; EMU="${EMU:-$HOME/fm1w/fm1-emu}"; O="${OUT:-$HOME/fm1w/slimehedron/out}/learn"
HERE="$(cd "$(dirname "$0")" && pwd)"; R="$HOME/local/root"; export LD_LIBRARY_PATH="$R/usr/lib/x86_64-linux-gnu"
. "$(dirname "$0")/tidy.sh"; tidy "$O"
rm -rf "$O"; mkdir -p "$O"
exec python3 - "$O" "$FW" "$EMU" "$HERE" <<'EOF'
import os, re, struct, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
O, FW, EMU, HERE = sys.argv[1:5]
sym = {}
for ln in subprocess.run([os.path.expanduser("~/.jieli/toolchain/common/bin/objdump"), "-t", FW[:-5] + ".elf"], capture_output=True, text=True).stdout.splitlines():
    p = ln.split()
    if len(p) > 3 and re.fullmatch("[0-9a-f]+", p[0]): sym[p[-1]] = int(p[0], 16)
def run(n, keys, ms):
    e = dict(os.environ, FM1_STRICT="1", FM1_NO_PLAY="1", FM1_DUMPRAM=f"{O}/{n}.ram", FM1_BENCH_KEYS=keys)
    r = subprocess.run(["./target/release/fm1-live", "--fwsc", FW, "--flash-chip", "uc25hq80", "--midi", "none", "--shot", str(ms), "--lcd-only"], cwd=EMU, env=e, capture_output=True, text=True)
    d = open(f"{O}/{n}.ram", "rb").read() if r.returncode == 0 else b""
    def g(v, f="B", k=1): a = sym[v] - 0x1C00000; return list(struct.unpack_from(f"<{k}{f}", d, a))
    return dict(q=g("sl_lq")[0], right=g("sl_lright", "I")[0], ans=g("sl_lans", "h", g("sl_lan")[0] or 1), at=g("sl_lat")[0], root=g("sl_root")[0], scale=g("sl_scale")[0], ls=g("sl_lscale")[0], which=g("sl_lwhich")[0], bpm=g("sl_mdbg", "I", 4)[3], run=g("sl_run")[0], adv=g("sl_adv")[0], lrn=g("sl_lrn")[0], notes=g("sl_tdbg", "I", 11)[10]) if d else None
fails = 0
def ok(c, m):
    global fails
    print(("  PASS  " if c else "  FAIL  ") + m); fails += not c
src = open(HERE + "/../slime.c").read(); mus = open(HERE + "/../../core/music.c").read()
SC = re.findall(r'"(\w+)"', re.search(r"SL_SCALES\[SL_NSCALE\] = \{(.*?)\};", src, re.S).group(1))
def cents(n):
    m = re.search(r'S\("' + n + r'", ([^)]*)\)', mus); return [float(x) for x in re.findall(r"-?\d+(?:\.\d+)?", re.sub(r"(?<=\d)f", "", m.group(1)))] if m else None
def snap(c, midi, root):                                   # slime.c sl_snap_cents
    if len(c) > 12: d = midi - root; return c[d % len(c)] + 1200 * (d // len(c))
    want = (midi - root) * 100; o = want // 1200; w = want - o * 1200
    return min([x + 1200 * o for x in c + [1200.0]], key=lambda x: abs(x - want))
def near(a, b): d = (a - b) % 1200; return d <= 1.5 or d >= 1198.5
def keyfor(which, c, ans, root, want=True):
    for k in range(27):
        m = 53 + k; hit = ((m % 12) in (1, 3, 6, 8, 10)) == (ans == 350) if which == 3 else near(snap(c, m, root), ans)
        if hit == want: return k
IN = "4400:HOME,4460:HOME^,4700:HOME,4760:HOME^"
def press(t, ks): return "".join(f",{t + 300 * i}:n{k},{t + 300 * i + 90}:n{k}^" for i, k in enumerate(ks))
RAST = SC.index("maqamRast"); PM = SC.index("pentaMaj"); step = (RAST - PM) % 52
cases = [(w, "pentaMaj", "".join(f",{5000 + 120 * i}:e2:1" for i in range(w))) for w in range(4)] + [(0, "maqamRast", "".join(f",{5000 + 45 * i}:e4:1" for i in range(step)) + ",7600:e5:1,7700:e5:1")]
T = 8000; LISTEN = f",{T}:PLAY,{T + 60}:PLAY^"; A = T + 4000
pre = [IN + c[2] + LISTEN for c in cases]
with ThreadPoolExecutor(6) as ex:
    first = list(ex.map(lambda i: run(f"ask{i}", pre[i], A - 100), range(5)))
    jobs = []
    for i, (w, s, _) in enumerate(cases):
        f = first[i]
        if not f: jobs += [None, None]; continue
        c = cents(s); good = [keyfor(w, c, a, f["root"]) for a in f["ans"]]; bad = keyfor(w, c, f["ans"][0], f["root"], False)
        jobs.append(ex.submit(run, f"good{i}", pre[i] + press(A, good), A + 300 * len(good) + 200))
        jobs.append(ex.submit(run, f"show{i}", pre[i] + press(A, [bad]), A + 6000))
        jobs.append(ex.submit(run, f"miss{i}", pre[i] + press(A, [bad]) + press(A + 6000, good), A + 6000 + 300 * len(good) + 200))
    early = ex.submit(run, "early", IN + press(6000, range(0, 12)), 10500); back = ex.submit(run, "back", IN + ",5000:HOME,5060:HOME^,5300:PLAY,5390:PLAY^,5600:e2:1", 11000); base = ex.submit(run, "base", "", 5000)
    res = [j and j.result() for j in jobs]; early, back, base = early.result(), back.result(), base.result()
L = "find copy climb between find".split()
for i, (w, s, _) in enumerate(cases):
    f = first[i]; tag = "4" if i == 4 else "1"
    g, sh, m = res[3 * i:3 * i + 3]
    ok(bool(f) and f["lrn"] == 1 and f["q"] == 2 and f["which"] == w and SC[f["ls"]] == s, f"{tag}. {L[i]} in {s}: asked, and waiting for the keys ({f['ans']} cents)")
    ok(bool(g) and g["right"] == 1 and g["q"] == 0, f"{tag}. {L[i]} in {s}: the right keys count ({g['right']}), a new question waits")
    ok(bool(sh) and sh["q"] == 3 and sh["right"] == 0 and sh["ans"] == f["ans"], f"2. {L[i]} in {s}: a miss plays it again and shows it (state {sh['q']})")
    ok(bool(m) and m["q"] == 0 and m["right"] == 0, f"2. {L[i]} in {s}: the right keys then go on, not counted ({m['right']})")
ok(early["q"] == 0 and early["right"] == 0, "3. keys before listening are not answers")
ok(all(r["scale"] == base["scale"] and r["bpm"] == base["bpm"] for r in first), f"4. the band's scale and tempo are untouched ({SC[base['scale']]}, {base['bpm']} bpm)")
bad = []
for n in SC:
    c = cents(n)
    if not c: bad.append(n + " (not read)"); continue
    for x in c[:12]:                                       # (a lesson asks for 12 notes at most: slime.c)
        if not any(near(snap(c, m, 60), x) for m in range(53, 80)): bad.append(f"{n} {x:.0f}")
ok(not bad, "5. every note a lesson asks for, in all 52 scales, has a key" + (": not " + ", ".join(bad[:12]) if bad else ""))
ok(back["adv"] == 0 and back["lrn"] == 0 and back["run"] == 1 and back["notes"] > 0, f"6. HOME again: vibes, and PLAY plays ({back['notes']} notes)")
print("learn: the lessons, a miss teaches, every scale" if not fails else f"{fails} FAILED"); sys.exit(1 if fails else 0)
EOF
