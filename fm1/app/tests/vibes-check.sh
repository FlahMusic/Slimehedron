#!/bin/sh
# SPDX-License-Identifier: LicenseRef-FlahMusic
# Slimehedron for the FM-1: VIBES on HOME (ADR 0016; slime_ui.c SL_MOOD, sl_energy, sl_light), in fm1-emu STRICT (after
# build.sh). Flah 2026-12-21: "controls that rely more on vibes ... give option to switch between the default vibes
# and advanced controls". Its 19 runs go side by side (emulated time: they do not slow each other's result). ~1 min.
#   1. each of the 7 moods (knob 1, one click each): its scale, rhythm, tempo and three sounds are the band's, notes fall
#   2. surprise: every part of it is one of the moods'; the clicks after it go deeper (ADR 0019): a scale between the keys,
#      then portals, then a shard; a click back is game again, in the shape it had, with no portals (a shape a hand picked over
#      the shard stays); energy up from the shard never slows the music
#   3. energy (knob 2) from end to end: calm slower than wild by half again, more notes; back and forth, no creep
#   4. light (knob 3) dark: the sound's centre falls; and the filter holds through a new melody sound
#   5. HOME again: knob 1 is the shape, no mood is picked; HOME twice more (past learn, learn-check.sh): the moods are back
#   6. power off and on: advanced, the mood's band, the energy and the light come back
#   7. the picture never drops under 30 a second in any of the moods
# Sabotage: SLIME_EXTRA=-DSL_SAB_NOLIGHT=1 (4 fails), -DSL_SAB_NOADV=1 (5 and 6 fail), -DSL_SAB_CREEP=1 (3 fails).
#   sh fm1/app/tests/vibes-check.sh
set -eu
HERE0="$(cd "$(dirname "$0")" && pwd)"
FW="${FW:-$HOME/fm1w/slimehedron/fw/normal.fwsc}"
EMU="${EMU:-$HOME/fm1w/fm1-emu}"
O="${OUT:-$HOME/fm1w/slimehedron/out}/vibes"
ELF="${FW%.fwsc}.elf"
R="$HOME/local/root"; export LD_LIBRARY_PATH="$R/usr/lib/x86_64-linux-gnu"
A="$("$HOME/.jieli/toolchain/common/bin/objdump" -t "$ELF" | awk '$NF=="sl_dbg"{print $1}')"
. "$(dirname "$0")/tidy.sh"; tidy "$O"
rm -rf "$O"; mkdir -p "$O"
cd "$EMU"
run() {   # NAME KEYS MS [--record]
  FM1_STRICT=1 FM1_NO_PLAY=1 FM1_DUMP="$A" FM1_DUMPRAM="$O/$1.ram" FM1_BENCH_KEYS="$2" ./target/release/fm1-live --fwsc "$FW" --flash-chip uc25hq80 \
    --flash "$O/$1.flash" --midi none --shot "$3" --lcd-only ${4:-} ${4:+"$O/$1"} > "$O/$1.log" 2>&1 || echo "EMU FAILED" >> "$O/$1.log"
}
clicks() { python3 -c "import sys; n,t,e,d,g=map(int,sys.argv[1:]); print(','.join(f'{t+i*g}:e{e}:{d}' for i in range(n)))" "$@"; }
P="4300:PLAY,4390:PLAY^"
for i in 1 2 3 4 5 6 7 8; do run "m$i" "$P,$(clicks $i 4700 2 1 120)" 11000 & done
for i in 9 10 11; do run "m$i" "$P,$(clicks $i 4700 2 1 120)" 11000 & done
run home "$P,4500:e5:1,4560:e5:1,$(clicks 11 4700 2 1 120),$(clicks 1 7000 2 -1 120)" 11000 &
run hand "$P,$(clicks 11 4700 2 1 120),6500:e5:-1,$(clicks 1 7000 2 -1 120)" 11000 &
run up "$P,$(clicks 11 4700 2 1 120),7000:e3:1" 11000 &
MID="$P,$(clicks 6 4700 2 1 120)"
for c in 8000 14000; do run calm$c "$MID,$(clicks 30 6000 3 -1 60)" $c & run wild$c "$MID,$(clicks 30 6000 3 1 60)" $c & done   # (the notes between the two)
run creep "$MID,$(clicks 30 5500 3 1 45),$(clicks 30 7000 3 -1 45),$(clicks 30 8500 3 1 45),$(clicks 30 10000 3 -1 45),$(clicks 30 11500 3 1 45)" 13200 &
S="$P,$(clicks 1 4700 2 1 120),5000:GLO,5060:GLO^,5200:e5:-127,5300:e5:-127,5400:e3:-127,5500:e3:-127,5700:HOME,5760:HOME^"   # (the melody and chords alone)
run bright "$S,$(clicks 30 6000 4 1 60)" 15000 --record &
run dark "$S,$(clicks 30 6000 4 -1 60),8200:e0:1,8700:e0:-1" 15000 --record &
( run adv "4400:HOME,4460:HOME^,4700:e2:1,5000:e2:1" 6500
  run back "4400:HOME,4460:HOME^,4700:HOME,4760:HOME^,4900:HOME,4960:HOME^,5200:e2:1" 6500 ) &
( run off "$(clicks 4 4700 2 1 120),$(clicks 4 5500 3 1 80),$(clicks 3 6000 4 -1 80),6500:HOME,6560:HOME^" 12500
  cp "$O/off.flash" "$O/on.flash"; run on "" 8000 ) &
wait
python3 - "$O" "$ELF" "$(dirname "$0")" <<'EOF'
import os, re, struct, subprocess, sys
import numpy as np
O, elf = sys.argv[1:3]
sym = {}
for ln in subprocess.run([os.path.expanduser("~/.jieli/toolchain/common/bin/objdump"), "-t", elf], capture_output=True, text=True).stdout.splitlines():
    p = ln.split()
    if len(p) > 3: sym[p[-1]] = int(p[0], 16) if re.fullmatch("[0-9a-f]+", p[0]) else 0
fails = 0
def ok(c, m):
    global fails
    print(("  PASS  " if c else "  FAIL  ") + m); fails += not c
class Ram:
    def __init__(s, n): s.d = open(f"{O}/{n}.ram", "rb").read(); s.log = open(f"{O}/{n}.log").read()
    def u8(s, v, n=1): a = sym[v] - 0x1C00000; return list(s.d[a:a + n])
    def u32(s, v, n=1): a = sym[v] - 0x1C00000; return list(struct.unpack(f"<{n}I", s.d[a:a + 4 * n]))
    def band(s): return dict(scale=s.u8("sl_scale")[0], kit=s.u8("sl_kit")[0], snd=s.u8("sl_snd_of", 3), bpm=s.u32("sl_mdbg", 4)[3], vx=s.u8("sl_vx")[0], vy=s.u8("sl_vy")[0], adv=s.u8("sl_adv")[0], space=s.u8("sl_space")[0], mood=s.u8("sl_mood")[0], notes=s.u32("sl_tdbg", 11)[10], filt=s.u8("sl_fxs")[0], shape=s.u8("sl_shape")[0])
    def fps(s): w = int(re.search(r"dump 0x[0-9a-f]+: \S+ \S+ \S+ ([0-9a-f]+)", s.log).group(1), 16); return ((w >> 8) & 0xFFF) / 10
src = open(os.environ.get("SRC", "/mnt/c/flah plugins/plinky/fm1/app") + "/slime_ui.c").read()
M = [(m[0], m[1], m[2], int(m[3]), [int(x) for x in m[4].split(",")]) for m in re.findall(r'\{"(\w+)", "(\w+)", "(\w+)", (\d+), \{([\d, ]+)\}', src)]
sc = re.search(r"SL_SCALES\[SL_NSCALE\] = \{(.*?)\};", open(os.environ.get("SRC", "/mnt/c/flah plugins/plinky/fm1/app") + "/slime.c").read(), re.S).group(1)
SC = re.findall(r'"(\w+)"', sc); KIT = "pop rock disco bossa jazz samba conga march chip beep industrial".split()
assert len(M) == 7
seen = []
for i, (n, s, k, b, snd) in enumerate(M):
    r = Ram(f"m{i + 1}"); v = r.band(); seen.append((v["scale"], v["kit"], tuple(v["snd"])))
    ok("EMU FAILED" not in r.log and SC[v["scale"]] == s and KIT[v["kit"]] == k and v["bpm"] == b and v["snd"] == snd and v["notes"] > 5,
       f"1. {n}: {SC[v['scale']]}, {KIT[v['kit']]}, {v['bpm']} bpm, sounds {v['snd']}, {v['notes']} notes in 6 s")
v = Ram("m8").band()
ok(v["mood"] == 7 and SC[v["scale"]] in {m[1] for m in M} and KIT[v["kit"]] in {m[2] for m in M} and v["snd"] in [m[4] for m in M] and v["bpm"] in {m[3] for m in M} and v["notes"] > 5,
   f"2. surprise: {SC[v['scale']]}, {KIT[v['kit']]}, {v['bpm']} bpm, sounds {v['snd']}")
q2, q3, q4, hm = (Ram(k).band() for k in ("m9", "m10", "m11", "home")); far = SC.index("maqamRast")
ok(q2["scale"] >= far and q3["scale"] >= far and q3["space"] == 1 and q4["scale"] >= far and q4["space"] == 1 and q4["shape"] >= 9 and min(q["notes"] for q in (q2, q3, q4)) > 5,
   f"2. deeper: {SC[q2['scale']]}; {SC[q3['scale']]} with portals; {SC[q4['scale']]}, portals, shape {q4['shape']}; notes {q2['notes']}, {q3['notes']}, {q4['notes']}")
ok(hm["mood"] == 6 and SC[hm["scale"]] == M[6][1] and hm["shape"] == 5 and hm["space"] == 0, f"2. a click back: {SC[hm['scale']]}, shape {hm['shape']} (it had 5), portals {hm['space']}")
hd2, up = Ram("hand").band(), Ram("up").band()
ok(hd2["mood"] == 6 and hd2["shape"] >= 8, f"2. a shape picked by hand over the shard stays: {hd2['shape']}")
ok(up["vx"] == 100 and up["bpm"] >= q4["bpm"], f"2. energy up from the shard: {q4['bpm']} to {up['bpm']} bpm")
c, w, z = Ram("calm14000").band(), Ram("wild14000").band(), Ram("creep").band()
for q, k in ((c, "calm8000"), (w, "wild8000")): q["notes"] -= Ram(k).band()["notes"]
ok(c["vx"] == 0 and w["vx"] == 100 and 1.4 < w["bpm"] / c["bpm"] < 1.6 and w["notes"] > c["notes"] * 1.3, f"3. calm to wild: {c['bpm']} to {w['bpm']} bpm, {c['notes']} to {w['notes']} notes in 6 s")
ok(z["vx"] == 100 and z["bpm"] == w["bpm"], f"3. back and forth twice more: {z['bpm']} bpm, no creep")
def centre(n):
    a = np.frombuffer(open(f"{O}/{n}/audio.raw", "rb").read(), "<i2").reshape(-1, 2).astype(float).mean(1) / 32768
    a = a[int(10 * 44118):]; f = np.abs(np.fft.rfft(a * np.hanning(len(a)))) ** 2; hz = np.fft.rfftfreq(len(a), 1 / 44118); return (f * hz).sum() / f.sum(), np.sqrt((a ** 2).mean())
(hb, lb), (hd, ld) = centre("bright"), centre("dark"); d = Ram("dark").band()
ok(hb > hd * 1.1 and ld > lb * .3 and d["filt"] > 127, f"4. bright to dark: the sound's centre {hb:.0f} to {hd:.0f} Hz, {20 * np.log10(ld / lb):.1f} dB; the filter {d['filt'] - 256 if d['filt'] > 127 else d['filt']} after two new sounds")
a, b = Ram("adv").band(), Ram("back").band()
ok(a["adv"] == 1 and a["mood"] == 255 and a["shape"] == 5, f"5. HOME again: knob 1 is the shape (hexagon + 2 = {a['shape']}), no mood")
ok(b["adv"] == 0 and b["mood"] == 0 and b["shape"] == 3, f"5. HOME twice more: knob 1 is the mood again ({b['mood']}), the shape left alone")
x, y = Ram("off").band(), Ram("on").band()
ok(y["adv"] == 1 and all(x[k] == y[k] for k in ("scale", "kit", "snd", "mood", "vx", "vy", "filt")) and SC[y["scale"]] == "harmMin", f"6. off and on: advanced, {SC[y['scale']]}, {KIT[y['kit']]}, energy {y['vx']}, light {y['vy']}, filter {y['filt'] - 256 if y['filt'] > 127 else y['filt']}")
f = [Ram(f"m{i + 1}").fps() for i in range(7)]
ok(min(f) >= 30, "7. pictures a second, the worst 5 s of each mood: " + ", ".join(f"{q:.0f}" for q in f))
print("vibes: moods, energy, light and the switch" if not fails else f"{fails} FAILED"); sys.exit(1 if fails else 0)
EOF
