#!/usr/bin/env python3
"""A whole session on the FM-1 in fm1-emu, as a person would play it: every button, every encoder, every page's views,
the double taps, the session kept over a power cycle (REC's projects: project-check.sh).
    session.py keys OUTFILE      the key script (fm1-live FM1_BENCH_KEYS @FILE) and, on stdout, the moments to look at
Times are ms of firmware time (the boot takes ~1.3 s). Encoders: e0 SELECT, e1 ALGORITHM, e2..e5 KNOB 1..4, e6 PRESETS."""
import sys

ev, marks = [], []


def press(t, b, hold=90):
    ev.append(f"{t}:{b}"); ev.append(f"{t + hold}:{b}^")


def turn(t, e, n):
    ev.append(f"{t}:e{e}:{n}")


def mark(t, what):
    marks.append((t + 260, what))           # (the label shows for 1.5 s; 260 ms after the action)


def note(t, n, hold=160):
    ev.append(f"{t}:n{n}"); ev.append(f"{t + hold}:n{n}^")


# 0. power-on: the splash (the slime drops in, headphones on, the twinkle with its stars, the chord and the name, the
#    fade), then it waits for PLAY; keys play their notes while stopped (no ball: the tank waits)
for ms, what in ((560, "splash: he drops in"), (980, "splash: headphones"), (1700, "splash: the twinkle"), (2700, "splash: the name"),
                 (3900, "splash: the fade"), (4700, "stopped: press play")):
    marks.append((ms, what))
t = 5000
note(t, 7); note(t + 400, 11); mark(t + 400, "keys play while stopped (no ball)"); t += 1400
# 1. SONG (SCL), set up stopped: tempo, key, scale, the key journey on and off again; SCL again (harmony): a chord every
#    4 bars, a new shape every 128 bars (the rhythm is on DRUMS x2 since 2026-12-01)
press(t, "SCL"); mark(t, "song page"); t += 900
turn(t, 2, 10); mark(t, "tempo"); t += 1100
turn(t, 3, -3); mark(t, "key down 3"); t += 1100
turn(t, 4, 2); mark(t, "scale: dorian"); t += 1100
turn(t, 5, 1); mark(t, "key journey: moves"); t += 1100
turn(t, 5, -1); mark(t, "key journey: stays"); t += 1100
press(t, "SCL"); mark(t, "song 2/2: harmony"); t += 900
turn(t, 2, 1); mark(t, "a chord every 4 bars"); t += 1100
turn(t, 3, 1); mark(t, "new shape every 128 bars"); t += 1100
# 2. the three sounds, on the left knobs (any page): SELECT the melody's, ALGORITHM the bass's, PRESETS the chords'
turn(t, 0, 1); mark(t, "melody sound +1"); t += 1200
turn(t, 1, 2); mark(t, "bass sound +2"); t += 1200
turn(t, 6, 1); mark(t, "chords sound +1"); t += 1200
# 3. SOUND (ENV): the melody's attack and release; ENV x2: the bass's decay; ENV x3: the chords' attack
press(t, "ENV"); mark(t, "sound: melody"); t += 900
turn(t, 2, 4); mark(t, "melody attack"); t += 1000
turn(t, 5, 3); mark(t, "melody release"); t += 1000
press(t, "ENV"); mark(t, "sound: bass"); t += 900
turn(t, 3, -4); mark(t, "bass decay shorter"); t += 1000
press(t, "ENV"); mark(t, "sound: chords"); t += 900
turn(t, 2, 3); mark(t, "chords attack"); t += 1000
press(t, "HOME"); mark(t, "back to the tank"); t += 900
# 4. TANK (HOME), vibes: a mood, its energy, its light; HOME again, advanced: the shape, spin, portals on and off
turn(t, 2, 1); mark(t, "mood: sunny"); t += 900
turn(t, 2, 1); mark(t, "mood: sleepy"); t += 1300
turn(t, 3, 6); mark(t, "energy"); t += 1000
turn(t, 4, -5); mark(t, "light"); t += 1000
press(t, "HOME"); mark(t, "advanced: the knobs' names"); t += 1300
turn(t, 2, 1); mark(t, "shape +1 (stopped: at once)"); t += 1300
turn(t, 3, 3); mark(t, "spin"); t += 1000
turn(t, 4, 1); mark(t, "portals on"); t += 1300
turn(t, 4, -1); mark(t, "portals off"); t += 1300
press(t, "PLAY"); mark(t, "play"); t += 2500
# 5. FX: the melody's effect; FX: the bass's filter; FX: the chords' chorus; FX: the drums' punch; FX: the returns
press(t, "FX"); mark(t, "fx: melody"); t += 800
turn(t, 4, 1); mark(t, "melody effect"); t += 1000
press(t, "FX"); mark(t, "fx: bass"); t += 800
turn(t, 2, -12); mark(t, "bass low-pass"); t += 1100
press(t, "FX"); mark(t, "fx: chords"); t += 800
turn(t, 4, 1); mark(t, "effect: chorus"); t += 900
turn(t, 5, 10); mark(t, "chorus amount"); t += 1000
press(t, "FX"); mark(t, "fx: drums"); t += 800
turn(t, 3, 15); mark(t, "drums punch"); t += 1100
press(t, "FX"); mark(t, "fx: delay, reverb"); t += 800
turn(t, 3, 5); mark(t, "delay repeats"); t += 1000
turn(t, 4, 5); mark(t, "reverb room"); t += 1000
press(t, "HOME"); mark(t, "back to the tank"); t += 900
# 6. MIXER (GLO): the bass up; GLO: the chords panned left; GLO: their delay send; GLO: their reverb send; the keys:
#    the bass muted and back, the drums soloed and back
press(t, "GLO"); mark(t, "mixer: levels"); t += 900
turn(t, 3, 4); mark(t, "bass +2 db"); t += 1100
press(t, "GLO"); mark(t, "mixer: pan"); t += 900
turn(t, 4, -12); mark(t, "chords pan left"); t += 1000
press(t, "GLO"); mark(t, "mixer: delay sends"); t += 900
turn(t, 4, 5); mark(t, "chords delay send"); t += 1000
press(t, "GLO"); mark(t, "mixer: reverb sends"); t += 900
turn(t, 4, 5); mark(t, "chords reverb send"); t += 1000
note(t, 2); mark(t, "bass muted (key 2)"); t += 2500
note(t, 2); mark(t, "bass back"); t += 1500
note(t, 12); mark(t, "drums solo (key 12)"); t += 3500
note(t, 12); mark(t, "solo off"); t += 1500
press(t, "HOME"); mark(t, "back to the tank"); t += 900
# 6. REC: the projects page (project-check.sh saves and loads; here only the page); keys played over it are the hand's
press(t, "REC"); mark(t + 300, "rec: projects page"); t += 900
for k, n in enumerate([7, 9, 11, 14]):
    note(t + k * 540, n);
t += 4 * 540 + 400
# 7. the octave
press(t, "OCTUP"); mark(t, "octave 1"); t += 800
ev.append(f"{t}:OCTDN"); ev.append(f"{t + 40}:OCTUP"); ev.append(f"{t + 200}:OCTDN^"); ev.append(f"{t + 220}:OCTUP^")
mark(t + 40, "both octave buttons: 0"); t += 1200
note(t, 16); note(t + 700, 18); t += 1600
# 8. CHORDS (EDIT): EDIT: a chart (the scale's own first); EDIT: back to the slots, chord 3 picked, a key sets it
press(t, "EDIT"); mark(t, "chords page"); t += 900
press(t, "EDIT"); mark(t, "chords 2/2: all"); t += 900
turn(t, 3, 1); mark(t, "chart: the next"); t += 1500
turn(t, 2, 4); mark(t, "chords: 8 (continued)"); t += 1500
press(t, "EDIT"); mark(t, "chords 1/2"); t += 900
turn(t, 2, 2); mark(t, "chord 3 picked"); t += 900
note(t, 12); mark(t, "a key: chord 3 on its degree"); t += 1500
press(t, "HOME"); mark(t, "tank: the progression plays"); t += 4500
# 9. DRUMS (SEQ): my pattern from the rhythm, the hat lane on 8ths, a step off; SEQ: the kit: rock's, tuned down, a rhythm, swing
press(t, "SEQ"); mark(t, "drums: kit (SEQ opens on it, 2026-12-01)"); t += 900
turn(t, 2, 2); mark(t, "kit: rock's"); t += 1200
turn(t, 3, -2); mark(t, "tune -2"); t += 1000
turn(t, 4, 2); mark(t, "rhythm: +2 (disco)"); t += 1000
turn(t, 5, 3); mark(t, "swing up"); t += 1000
press(t, "SEQ"); mark(t, "drums: pattern"); t += 900
turn(t, 5, 1); mark(t, "pattern: mine (from the rhythm)"); t += 1200
turn(t, 2, 2); mark(t, "lane: hat"); t += 900
turn(t, 3, 2); mark(t, "fill: hat on 8ths"); t += 1200
note(t, 2); mark(t, "a step off (key 2)"); t += 1500
press(t, "HOME"); mark(t, "tank: my pattern plays"); t += 4500
# 9b. MIDI (SAVE): the melody on channel 2; SAVE: the clock out off and on again
press(t, "SAVE"); mark(t, "midi: channels"); t += 900
turn(t, 2, 1); mark(t, "melody: channel 2"); t += 1000
press(t, "SAVE"); mark(t, "midi: in, clock"); t += 900
turn(t, 5, -1); mark(t, "clock out off"); t += 1000
turn(t, 5, 1); mark(t, "clock out on"); t += 1000
press(t, "HOME"); mark(t, "back to the tank"); t += 900
# 10. the arp on (its page: a pattern, the rate) and off, randomize on with its four amounts, a new shape
press(t, "ARP"); mark(t, "arp on"); t += 900
turn(t, 2, 1); mark(t, "arp: random"); t += 900
turn(t, 3, 2); mark(t, "arp rate 1/16"); t += 1800
press(t, "ARP"); mark(t, "arp off"); t += 1500
press(t, "LFO"); mark(t, "randomize on (its page)"); t += 900
turn(t, 2, 12); mark(t, "shapes"); t += 900
turn(t, 3, 12); mark(t, "hands"); t += 900
turn(t, 4, 14); mark(t, "drums"); t += 900
turn(t, 5, 10); mark(t, "chords"); t += 900
press(t, "HOME"); mark(t, "back to the tank"); t += 900
turn(t, 2, 1); mark(t, "shape +1 (a new shape)"); t += 6000
# 12. play from the top; let it run; stop; the session saves itself 3 s later
press(t, "PLAY", 60); press(t + 150, "PLAY", 60); mark(t + 150, "from the top"); t += 20000
mark(t, "the song, running")
press(t, "PLAY"); mark(t, "stop (the session saves)"); t += 6000
END = t
open(sys.argv[2], "w").write(",".join(ev))
for m, w in marks:
    print(m, w)
print("END", END)
