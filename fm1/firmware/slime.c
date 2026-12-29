/* SPDX-License-Identifier: GPL-3.0-only */
/* Slimehedron for the FM-1: the bridge between Slimehedron (fm1/core: the tank, the band) and SLOOP's sound engines
 * (isod89/sloop-fm1, GPL-3.0-only, a Felucca fork). SLOOP is a unity build; this file is included before audio.c and
 * touches no SLOOP source: it calls trk_note_on / trk_note_off / drum_on and writes a started voice's `fine`.
 *
 * Once per control block (CTL samples, slime_block), off the SAMPLE count (never a screen frame):
 *  - the tank's 60 Hz ticks; each hit becomes a note on track 1 when the tank says it sounds (the next grid line if
 *    quantize held it), in the wall's exact pitch;
 *  - the band (fm1/core/band.c, the site's drummer, bass player and keyboard player, note for note): a plan per bar,
 *    played a sixteenth at a time: drums on SLOOP's drum voices, bass on track 2, chords on track 3.
 * The band keeps its own clock across shape reforms; a reform waits for the next downbeat and restarts the tank's
 * grid on it, so the balls' beat lock and the band stay on one grid.
 *
 * Microtonal pitch: SLOOP's notes are MIDI numbers. A note's cents go to the nearest MIDI note, and the rest (up to
 * +-50 cents) into voice_t.fine, the per-voice fine factor SLOOP's unison detune and TUNE already use (voice.c: 1 cent
 * = 2.367 units). Measured by host/slimehost.c `pitch`. */
#include "tank.h"
#include "band.h"
double sin(double), floor(double);         /* libm (the toolchain's on the device; floatify makes them sinf, floorf) */
float sinf(float), cosf(float), powf(float, float), log10f(float), expf(float);   /* (the drum bus: single precision already) */

#ifndef SL_LOG
#define SL_LOG(...) ((void)0)    /* the host bench logs the harmony and the melody (auto-check.sh) */
#endif
#define SL_TRK_MEL 0u           /* the tank's melody and the pane chimes */
#define SL_TRK_BASS 1u
#define SL_TRK_COMP 2u
#define SL_TRK_DRUM 0xFFu        /* a queued drum hit (sl_drum_hit), not a synth track */
static void sl_drum_hit(uint32_t note, uint32_t vel);
#ifdef SL_WILD                   /* the WILD build (ADR 0025): when each part last sounded (melody, bass, chords, drums), ms */
static volatile uint32_t sw_part_ms[4];
static uint8_t sw_part_off[4];
static uint32_t sw_tag;          /* the key or MIDI note being played now: its note-off waits for its release */
static volatile uint32_t sw_bend; static uint8_t sw_pedal;
#define SW_HOLD_S 20.0           /* a note whose release never comes ends by itself */
#endif
#define SL_TRK_CLICK 0xFEu       /* the count-in's click (SLOOP's metronome voice: to the speakers, never into the loop) */
#define SL_NQ 64u                /* notes waiting for their moment, and notes waiting for their note-off */
/* THE CONDUCTOR (2026-11-16). The tank and the band are simulated AHEAD of the audio clock, in the main loop, and queue
 * every note with its exact block; the audio interrupt only fires what is due. With the tank ticking inside the audio
 * interrupt, fm1-emu STRICT measured a 17.8 ms worst half against a 5.8 ms deadline and 2,975 missed deadlines over
 * 160 s, once the goo filled. The site does the same (drumSchedule's look-ahead). 45 ms covers the longest gap between
 * two calls of the scheduler (it runs between every band of the screen and while the main loop waits). */
#define SL_AHEAD_BLOCKS 62u      /* 45 ms */
/* everything the conductor queues (the band and the tank, together) sounds this much after its grid time, so a drum the
 * humanize puts early (a snare leaning in, the drummer's drift: at most 22 ms, band.c) still lands where it should.
 * A hand on a key is not delayed: it sounds at once. */
#define SL_LAT_BLOCKS 41u        /* 30 ms */

typedef struct { uint8_t on, trk, note, vel, mch, pad; int16_t fine; uint32_t at, hold; } sl_ev;   /* at, hold: blocks; mch: the
                                                                                                    * MIDI channel + 1 it went out on (0: none) */
#define SL_TRK_MOFF 0xFDu        /* a note-off for MIDI only (a drum hit's) */
#define SL_TRK_CLOCK 0xFCu       /* (unused: the MIDI clock runs off the audio clock, slime_hook) */

/* 99 KB: on the device it lives in SLOOP's .pool (zeroed at boot), never in the 96 KiB RAM region */
static sh_tank sl_tank __attribute__((section(".pool")));
static double sl_swing_want = 0.22;         /* what the swing is to be: it takes effect at the next bar line (slime_block), so
                                             * every 16th pair sums to two straight 16ths and the bar stays exact (a swing
                                             * changed between the two halves of a pair moved the bar: the loop's replays drifted,
                                             * check-host 10, 23 of 28 on time) */
static sh_band sl_band;
static sh_band_bar sl_bar;
static sl_ev sl_on_q[SL_NQ], sl_off_q[SL_NQ];
static volatile uint32_t sl_clock;   /* audio control blocks since boot: never reset (the interrupt counts it) */
static uint32_t sl_sim;          /* the block the conductor has simulated up to (runs ahead of sl_clock) */
static uint32_t sl_tick_us_max, sl_tick_goo_at_max, sl_tick_us_sum, sl_tick_n;
#ifdef SL_DEVICE
#define SL_LOCK() fm1_irq_off()  /* the main loop fills the queue the audio interrupt empties */
#define SL_UNLOCK() fm1_irq_on()
#else
#define SL_LOCK() ((void)0)
#define SL_UNLOCK() ((void)0)
#endif
static uint32_t sl_blocks;       /* control blocks since the tank (re)started: its own clock */
static uint32_t sl_ticks;        /* tank ticks run */
static double sl_next_bar_ms;
static int sl_root = 60;         /* the key: MIDI note of the scale's degree 0 (the web keeps it in 52..64) */
static uint32_t sl_gate_blocks;  /* how long a tank note holds its key down */
static struct { uint32_t hits, notes, mel_notes, drums_played, late, dropped, drum_hits, bass_notes, comp_notes, fills, bars; int32_t worst_late_blocks; } sl_stat;
static float sl_wash;                     /* the liquid's wash, 0..1, smoothed (sl_slime_morph): the sends bloom, the notes soften */
#define SL_SOFTEN 0.3f                    /* a melody note's velocity, less at a full tank (x 0.7: ~3 dB) */
static uint8_t sl_mel_on = 1, sl_drums_on = 1, sl_band_on = 1;
static uint32_t sl_step;         /* band sixteenths since the band started */
static double sl_step_left;      /* ms to the band's next sixteenth */
static uint8_t sl_reform_at_bar; /* a reform waiting for the next downbeat */
static void (*sl_reform_fn)(void);

/* a synthesized drum kit by its name (DRUM_KIT_NAMES: SLOOP's generated kits sit between the sampled and the user ones) */
static void sl_drum_kit(const char *name)
{
    uint32_t i, k;
    for (i = DRUM_SAMPLED; i < DRUM_USR; i++) {
        for (k = 0; name[k] && DRUM_KIT_NAMES[i][k] == name[k]; k++) {}
        if (!name[k] && !DRUM_KIT_NAMES[i][k]) { TDRUM->p[P_E0] = (int16_t)i; return; }
    }
}
/* each of the site's rhythms on the FM-1 kit closest to its character (the site's KITTONE style: 909 / acoustic /
 * brush / 808 / chip / stick), in band_tables.h order: pop rock disco bossa jazz samba conga march chip beep industrial */
static const char *const SL_KIT_SOUND[11] = {"SH POP", "SH ROCK", "SH DISCO", "SH BOSSA", "SH JAZZ", "SH SAMBA", "SH CONGA", "SH MARCH", "SH CHIP", "SH BEEP", "SH INDUS"};
/* (each rhythm plays the site's OWN kit: KITTONE rebuilt in SLOOP's drum synth, fm1/host/gen-kits.js; SLOOP's kits by
 * name before, 2026-11-16) */

static void slime_levels(void);

/* a factory preset onto a synth track: what ui.c apply_preset_to writes, without the UI's bookkeeping */
static void sl_preset(track_t *t, uint32_t engine, uint32_t pi)
{
    static const uint8_t FX_DEF[4] = {0, 24, 28, 36};
    const engine_t *e = ENGINES[engine % NENGINES];
    const preset_t *pr;
    uint32_t i;
    sound_change(t);
    t->eng_req = (uint8_t)(engine % NENGINES);
    for (i = 0; i < P_E0; i++) t->p[i] = TP[i].def;
    for (i = 0; i < 8u; i++) t->p[P_E0 + i] = e->edit[i].def;
    if (!e->npresets) return;
    pi %= e->npresets;
    pr = &e->presets[pi];
    t->preset = (uint8_t)pi;
    for (i = 0; i < 8u; i++) t->p[P_E0 + i] = (int16_t)pr->e[i];
    t->p[P_ATK] = pr->env[0]; t->p[P_DEC] = pr->env[1]; t->p[P_SUS] = pr->env[2]; t->p[P_REL] = pr->env[3];
    t->p[P_ED_FLT] = pr->fenv;
    t->p[P_ED_FX] = preset_trim(engine % NENGINES, pi);
    t->p[P_VOICE] = pr->mono ? V_LEGATO : V_POLY;
    for (i = 0; i < 4u; i++) t->p[P_DIST + i] = (int16_t)(pr->fx[i] ? pr->fx[i] - 1 : FX_DEF[i]);
    preset_extras(t->p, pr);
}
/* the preset called `name` on `engine`, or -1 */
static int sl_preset_named(uint32_t engine, const char *name)
{
    const engine_t *e = ENGINES[engine % NENGINES];
    uint32_t i, k;
    for (i = 0; i < e->npresets; i++) {
        for (k = 0; name[k] && e->presets[i].name[k] == name[k]; k++) {}
        if (!name[k] && !e->presets[i].name[k]) return (int)i;
    }
    return -1;
}
static void sl_sound_on(uint32_t ti, uint32_t engine, const char *name)
{
    int pi = sl_preset_named(engine, name);
    sl_preset(&trk[ti % NPART], engine, pi < 0 ? 0u : (uint32_t)pi);
}

/* a note in exact cents above `root`: the nearest MIDI note, the rest as the voice's fine factor */
static void sl_split_at(int root, double cents, int *note, int *fine)
{
    double semis = cents / 100.0;
    int n = (int)(semis < 0 ? semis - 0.5 : semis + 0.5);
    double rest = cents - 100.0 * n;                       /* -50..50 cents */
    *note = root + n;
    *fine = (int)(rest * 2.367 + (rest < 0 ? -0.5 : 0.5));
}
static void sl_split(double cents, int *note, int *fine) { sl_split_at(sl_root, cents, note, fine); }
/* the web's bassRootMidi: the key's note between E2 and D#3, whatever the key */
static int sl_bass_root(void) { int r = sl_root - 12; while (r > 51) r -= 12; while (r < 40) r += 12; return r; }

/* SLOOP is fading a track to a new engine or preset: a note now would wait in its own list and lose its fine pitch */
static int sl_busy(uint32_t ti)
{
    const track_t *t = &trk[ti % NPART];
    return t->xf_on || t->eng_req != t->engine || t->pold;
}
static void sl_note_on(uint32_t ti, int note, int vel, int fine)
{
    track_t *t = &trk[ti % NPART];
    uint32_t i, before = vage;
    if (note < 0 || note > 127) return;
    trk_note_on(t, (uint32_t)note, (uint32_t)clamp(vel, 1, 127));
    if (ti == SL_TRK_MEL) sl_stat.mel_notes++;
#ifdef SL_WILD
    if (ti < 3u) sw_part_ms[ti] = fm1_ms | 1u;
#endif
    if (fine)
        for (i = 0; i < NVOICE; i++)                       /* the voice(s) that note just started */
            if (t->v[i].active && t->v[i].note == note && t->v[i].age > before)
                t->v[i].fine += fine;
    sl_stat.notes++;
}
/* the note-off queue: the audio interrupt's alone */
static int sl_push_off(sl_ev e)
{
    uint32_t i;
    for (i = 0; i < SL_NQ; i++)
        if (!sl_off_q[i].on) { sl_off_q[i] = e; sl_off_q[i].on = 1; return 1; }
    sl_stat.dropped++;
    return 0;
}
/* the note queue: the conductor (main loop) fills it, the audio interrupt empties it */
static int sl_queue(sl_ev e)
{
    uint32_t i;
    int done = 0;
    SL_LOCK();
    for (i = 0; i < SL_NQ; i++)
        if (!sl_on_q[i].on) { sl_on_q[i] = e; sl_on_q[i].on = 1; done = 1; break; }
    SL_UNLOCK();
    if (!done) sl_stat.dropped++;
    return done;
}
static uint32_t sl_ms_to_block(double ms) { return ms <= 0 ? 0u : (uint32_t)(ms * (FS / 1000.0) / CTL + 0.5); }
/* a block on the conductor's timeline: now (sl_sim) + the latency + a nudge in ms (the humanize, early or late) */
static uint32_t sl_at(double nudge_ms)
{
    int32_t nb = (int32_t)(nudge_ms * (FS / 1000.0) / CTL + (nudge_ms < 0 ? -0.5 : 0.5));
    if (nb < -(int32_t)SL_LAT_BLOCKS) nb = -(int32_t)SL_LAT_BLOCKS;
    return sl_sim + SL_LAT_BLOCKS + (uint32_t)nb;
}
/* a pitched note queued for block `at`, held `hold` blocks */
static void sl_play_at(uint32_t ti, int root, double cents, int vel, uint32_t at, uint32_t hold)
{
    int note, fine;
    sl_ev e = {0};
    sl_split_at(root, cents, &note, &fine);
    if (note < 0 || note > 127) return;
    e.trk = (uint8_t)ti; e.note = (uint8_t)note; e.vel = (uint8_t)clamp(vel, 1, 127); e.fine = (int16_t)fine;
    e.at = at; e.hold = hold ? hold : 1u;
    sl_queue(e);
}
/* MIDI OUT, over USB (the FM-1's jack is MIDI in only): every note it plays, as the site sends them (sendMidi /
 * sendMidiAt), each part on its own channel, set on the MIDI page (SAVE): by default the melody on 1, the bass on 2, the
 * chords on 3, the drums on 10 (GM notes); a part can be off. A microtonal scale (a note off the 12 semitones) sends each
 * note's pitch bend (GM's +-2 semitones) on its part's channel just before it. The FM-1 has no MPE, so there is no
 * channel a note (Flah 2026-11-20): two chord notes bent differently at once share the later bend on the synth that
 * hears them. Notes from MIDI in are never echoed. The clock and the transport go out too (unless switched off, or a
 * clock is coming in). */
#ifdef SL_DEVICE
static uint8_t sl_micro;                     /* this scale has notes off the 12 semitones (set with the scale) */
static uint8_t sl_mch[4] = {0, 1, 2, 9};     /* the MIDI page: each part's channel (0..15; 16: off): melody, bass, chords, drums */
static uint8_t sl_min_ch;                    /* MIDI in: 0 every channel, 1..16 that one only (the drums' channel always plays the kit) */
static uint8_t sl_mclk_in = 1, sl_mo_en = 1, sl_mclk_out = 1;   /* follow a clock coming in; notes out; the clock and transport out */
static volatile uint32_t sl_mdbg[8];         /* MIDI in, out, realtime out, tempo, playing, balls, chord, hand chord + 1 */
static uint8_t sl_mo_mute;                   /* set while a note from MIDI in plays: it does not go back out */
static volatile uint32_t sl_mo_n, sl_mi_n;   /* MIDI messages sent / taken in (fm1-emu's tests read them) */
static void sl_mo(uint32_t st, uint32_t d1, uint32_t d2)
{
    midi_out_event((st >> 4) | st << 8 | (d1 & 127u) << 16 | (d2 & 127u) << 24);
    sl_mo_n++;
}
static uint8_t sl_mo_on(uint32_t trk, uint32_t note, uint32_t vel, int fine)   /* -> the channel + 1 it went out on */
{
    uint32_t ch;
    if (sl_mo_mute || !sl_mo_en) return 0;   /* a note that came in over MIDI: never echoed */
    if (trk == SL_TRK_DRUM) ch = sl_mch[3];
    else if (trk == SL_TRK_BASS) ch = sl_mch[1];
    else if (trk == SL_TRK_MEL) ch = sl_mch[0];
    else if (trk == SL_TRK_COMP) ch = sl_mch[2];
    else return 0;
    if (ch > 15u) return 0;                  /* that part: off */
    if (sl_micro && trk != SL_TRK_DRUM) {    /* the note's own bend: its cents off the semitone (fine: 2.367 a cent) */
        int32_t b = 8192 + (int32_t)((float)fine * (8192.0f / 200.0f / 2.367f) + (fine < 0 ? -0.5f : 0.5f));
        b = clamp(b, 0, 16383);
        sl_mo(0xE0u | ch, (uint32_t)b & 127u, (uint32_t)b >> 7);
    }
    sl_mo(0x90u | ch, note, vel ? vel : 1u);
    return (uint8_t)(ch + 1u);
}
static void sl_mo_off(const sl_ev *o) { if (o->mch) sl_mo(0x80u | (o->mch - 1u), o->note, 0u); }
#else
#define sl_mo_on(t, n, v, f) ((uint8_t)0)
#define sl_mo_off(o) ((void)0)
#endif
/* an ended note: the track's note-off (a MIDI-only one has none) and its MIDI note-off */
static void sl_off_fire(const sl_ev *o)
{
    if (o->trk < SL_TRK_MOFF) trk_note_off(&trk[o->trk % NPART], o->note);
    sl_mo_off(o);
}
/* a pitched note NOW, from the audio interrupt (a hand on a key: never quantized, never queued) */
static void sl_play_now(uint32_t ti, int root, double cents, int vel, uint32_t hold)
{
    int note, fine;
    sl_ev off = {0};
    if (sl_busy(ti)) return;
    sl_split_at(root, cents, &note, &fine);
    if (note < 0 || note > 127) return;
    sl_note_on(ti, note, vel, fine);
    off.trk = (uint8_t)ti; off.note = (uint8_t)note; off.at = sl_clock + (hold ? hold : 1u);
    off.mch = sl_mo_on(ti, (uint32_t)note, (uint32_t)vel, fine);
#ifdef SL_WILD
    if (sw_tag && ti == SL_TRK_MEL) { off.hold = sw_tag; off.at = sl_clock + sl_ms_to_block(SW_HOLD_S * 1000.0); }
#endif
    sl_push_off(off);
}
#ifdef SL_WILD
/* HELD NOTES. A tag: bit 31, bit 8 for a panel key (0..26) or not for a MIDI note; bit 30: let go while the pedal is down.
 * A short tap still rings its usual gate: the release only ever ends a note that has had it. */
#define SW_MIDI 0x80000000u
#define SW_KEY  0x80000100u
#define SW_WAIT 0x40000000u
static void sw_let_go(uint32_t tag)
{
    uint32_t k, least = sl_clock + (sl_gate_blocks ? sl_gate_blocks : 151u) / 2u;
    for (k = 0; k < SL_NQ; k++) if (sl_off_q[k].on && sl_off_q[k].hold == tag) {
        if (sw_pedal && !(tag & 0x100u)) sl_off_q[k].hold |= SW_WAIT;
        else { sl_off_q[k].hold = 0; sl_off_q[k].at = least; }
    }
}
static void sw_pedal_set(uint32_t down)
{
    uint32_t k;
    sw_pedal = (uint8_t)down;
    if (!down) for (k = 0; k < SL_NQ; k++) if (sl_off_q[k].on && (sl_off_q[k].hold & (SW_MIDI | SW_WAIT)) == (SW_MIDI | SW_WAIT)) { sl_off_q[k].hold = 0; sl_off_q[k].at = sl_clock + 1u; }
}
#endif

/* the tank (re)starts: its grid starts now. The queues are left alone: what rings is let go on time. */
static void slime_start(sh_tank_settings s, uint64_t seed, int root_midi)
{
    sl_root = root_midi;
    sl_blocks = sl_ticks = 0;
    sl_gate_blocks = sl_ms_to_block(110.0);
    sh_tank_init(&sl_tank, s, seed);
    sh_tank_start(&sl_tank, 0.0);
    sl_next_bar_ms = 240000.0 / (double)song.g[G_BPM];
}
/* the band starts (once): its clock, its kit, its sounds */
static void slime_band_start(int kit, uint32_t salt)
{
    sh_band_init(&sl_band, kit, salt);
    sl_drum_kit(SL_KIT_SOUND[sl_band.kit % 11]);
    sl_step = 0; sl_step_left = 0.0;
    slime_levels();
}
static void slime_set_kit(int kit)
{
    sh_band_set_kit(&sl_band, kit);
    sl_drum_kit(SL_KIT_SOUND[sl_band.kit % 11]);
    slime_levels();
}
/* the web's keyJourneyBars: about 90 s, snapped to an 8-bar phrase, 16..64 bars */
static int sl_journey_bars(double bpm)
{
    int want = (int)(90.0 / (240.0 / bpm) / 8.0 + 0.5) * 8;
    return want < 16 ? 16 : want > 64 ? 64 : want;
}

/* one band sixteenth: plan the bar on its 1, then play what falls on this step */
/* THE LOOP (REC). The site's record button counts you in on the beat and starts the take on a bar's first beat; the
 * FM-1 cannot keep audio (1 MB of flash), so its take is the NOTES a hand plays: each one's place in the bar (1/1536)
 * and its pitch as cents above the key, so the loop follows the key journey and snaps into a new scale. A hand is never
 * quantized: the notes keep their own timing. REC: count-in, take, REC again closes it at the end of its bar (1, 2, 4
 * or 8 bars; 8 closes by itself); on a playing loop REC records more into it (overdub) until pressed again. */
#define SL_LOOP_MAX 128u
#define SL_LOOP_RES 1536u       /* a bar in 1536ths: 1.6 ms at 100 bpm (a hand keeps its own timing) */
typedef struct { uint16_t pos; int16_t cents; uint8_t vel, pad; } sl_lev;
static sl_lev sl_loop_ev[SL_LOOP_MAX];
static volatile uint16_t sl_loop_n;
static volatile uint8_t sl_loop_bars;       /* the loop's length in bars (0: none yet) */
enum { SL_LOOP_OFF, SL_LOOP_ARMED, SL_LOOP_REC, SL_LOOP_PLAY };
static volatile uint8_t sl_loop_state, sl_loop_dub;
static volatile uint8_t sl_loop_countin;    /* the count-in's beats still to come (4 3 2 1, for the screen) */
static uint8_t sl_loop_count, sl_loop_stop, sl_loop_rec_bars, sl_loop_at;   /* downbeats to the take; its length once asked; bars taken; the loop's bar now */
static uint32_t sl_bar_block, sl_bar_blocks;    /* this bar's downbeat as it will sound (block), a bar's length (blocks) */
/* each downbeat as it will SOUND and what the loop does from it: the hand (audio interrupt) reads the newest one that
 * has begun, so a key pressed in the count-in is not taken and one pressed in the take lands in its own bar */
typedef struct { uint32_t block, bar_blocks; uint16_t base; uint8_t rec, pad; } sl_dbeat;
static sl_dbeat sl_db[4];
static volatile uint32_t sl_db_n;
static double sl_snap(double cents)          /* the nearest degree of the tank's scale (a loop kept through a new scale) */
{
    const sh_scale *sc = sl_tank.s.scale;
    double oct = floor(cents / 1200.0), in = cents - oct * 1200.0, best = 0, bd = 1e9;
    int d;
    for (d = 0; sc && d <= sc->n; d++) {
        double c = d == sc->n ? 1200.0 : (double)sc->cents[d], a = c > in ? c - in : in - c;
        if (a < bd) { bd = a; best = c; }
    }
    return sc ? oct * 1200.0 + best : cents;
}
static void sl_loop_hand(double cents, int vel)   /* the audio interrupt: a hand's note, cents above the key */
{
    uint32_t i, now = sl_clock, nb = sl_db_n, len, p;
    const sl_dbeat *b = 0;
    for (i = 0; i < 4u && i < nb; i++) {
        const sl_dbeat *c = &sl_db[(nb - 1u - i) & 3u];
        if ((int32_t)(now - c->block) >= 0) { b = c; break; }
    }
    if (!b || !(b->rec || (sl_loop_dub && sl_loop_state == SL_LOOP_PLAY && sl_loop_bars)) || sl_loop_n >= SL_LOOP_MAX) return;
    len = (sl_loop_bars ? sl_loop_bars : 8u) * SL_LOOP_RES;
    p = b->base + (now - b->block) * SL_LOOP_RES / (b->bar_blocks ? b->bar_blocks : 1u);
    sl_loop_ev[sl_loop_n].pos = (uint16_t)(p % len);
    sl_loop_ev[sl_loop_n].cents = (int16_t)(cents < -32000 ? -32000 : cents > 32000 ? 32000 : cents);
    sl_loop_ev[sl_loop_n].vel = (uint8_t)vel;
    sl_loop_n++;
}
/* THE HAND STEERS THE CHORDS (the site's noteManual / manualRoot, studio): each hand's note, its pitch class over the
 * key and when; on each bar the band takes the chord of the notes played in the last 1.6 s (band.c hand_deg). A
 * progression a person entered owns the harmony instead (band.c), and a loop's replay is not a hand. */
#define SL_HN 16u
static volatile uint8_t sl_hn_pc[SL_HN];
static volatile int16_t sl_hn_c[SL_HN];      /* (its cents over the key: the lowest one is the fallback's root) */
static volatile uint32_t sl_hn_at[SL_HN], sl_hn_w;
static int sl_hand_lowest;                   /* (the last bar's choice was the fallback's: slime_ui.c shows it) */
/* THE HAND'S CHORD (the site's manualRoot, band.c sh_band_hand_root, line for line: a major / minor triad fitted to the
 * pitch classes played, the root one you played, it and your last note voting). Flah 2026-11-25: over the LAST 2 BARS (the
 * site: 1.6 s), and "if not enough note information is being input, just base it off the lowest note last 2 bars as a
 * fallback": under 3 different notes in the window, the lowest note played is the root */
#define SL_HAND_BARS 2u
static int sl_hand_deg(void)                 /* the conductor, at a bar: the hand's chord, or -1 */
{
    uint8_t pcs[SL_HN], set[12] = {0};
    uint32_t w = sl_hn_w, i, win = (sl_bar_blocks ? sl_bar_blocks : sl_ms_to_block(2400.0)) * SL_HAND_BARS;
    int n = 0, distinct = 0, low = 32767;
    for (i = w > SL_HN ? w - SL_HN : 0u; i < w; i++)
        if ((int32_t)(sl_sim - sl_hn_at[i % SL_HN]) < (int32_t)win) {
            uint8_t pc = sl_hn_pc[i % SL_HN];
            pcs[n++] = pc; if (!set[pc % 12u]) { set[pc % 12u] = 1; distinct++; }
            if (sl_hn_c[i % SL_HN] < low) low = sl_hn_c[i % SL_HN];
        }
    if (!n || !sl_tank.s.scale) return -1;
    sl_hand_lowest = distinct < 3;
    if (sl_hand_lowest) { pcs[0] = (uint8_t)(((low < 0 ? (low - 50) / 100 : (low + 50) / 100) % 12 + 12) % 12); n = 1; }
    return sh_band_hand_root(sl_tank.s.scale, pcs, n);
}
static volatile uint32_t sl_hand_n;          /* hands' notes so far, and the last one's cents: a mini answers it (slime_ui.c) */
static volatile int32_t sl_hand_c;
static void sl_hand(double cents, int vel)   /* a hand's note (cents above the key): now, and into the loop if it records */
{
    int pc = ((int)(cents < 0 ? cents / 100.0 - 0.5 : cents / 100.0 + 0.5) % 12 + 12) % 12;
    sl_play_now(SL_TRK_MEL, sl_root, cents, vel, sl_gate_blocks ? sl_gate_blocks : 151u);
    sl_loop_hand(cents, vel);
    sl_hn_pc[sl_hn_w % SL_HN] = (uint8_t)pc; sl_hn_c[sl_hn_w % SL_HN] = (int16_t)(cents < -9999.0 ? -9999.0 : cents > 9999.0 ? 9999.0 : cents);
    sl_hn_at[sl_hn_w % SL_HN] = sl_clock; sl_hn_w = sl_hn_w + 1u;
    sl_hand_c = (int32_t)cents; sl_hand_n = sl_hand_n + 1u;
    SL_LOG("H %u %.0f\n", sl_clock, cents);
}
static void sl_loop_press(void)              /* REC (main loop, as the conductor) */
{
    if (sl_loop_state == SL_LOOP_OFF) {
        uint32_t rem = (16u - sl_step % 16u) % 16u;        /* sixteenths to the next downbeat, as the conductor stands */
        sl_loop_count = (uint8_t)(rem < 8u ? 2u : 1u);     /* (the site: under two beats away, take the bar after) */
        sl_loop_state = SL_LOOP_ARMED;
    } else if (sl_loop_state == SL_LOOP_ARMED) {
        sl_loop_state = SL_LOOP_OFF; sl_loop_countin = 0;  /* changed my mind */
    } else if (sl_loop_state == SL_LOOP_REC) {
        uint32_t had = sl_loop_rec_bars + 1u;              /* the bar it is in counts */
        sl_loop_stop = (uint8_t)(had <= 1u ? 1u : had <= 2u ? 2u : had <= 4u ? 4u : 8u);
    } else sl_loop_dub = (uint8_t)!sl_loop_dub;
}
static void sl_loop_clear(void)
{
    sl_loop_state = SL_LOOP_OFF; sl_loop_dub = 0; sl_loop_bars = 0; sl_loop_stop = 0; sl_loop_countin = 0; sl_loop_n = 0;
}
static void sl_loop_downbeat(void)           /* the conductor, on each bar's first sixteenth */
{
    sl_dbeat d;
    sl_bar_blocks = sl_ms_to_block(240000.0 / (double)song.g[G_BPM]);
    sl_bar_block = sl_at(0.0);
    if (sl_loop_state == SL_LOOP_ARMED) {
        if (sl_loop_count && --sl_loop_count == 0) { sl_loop_state = SL_LOOP_REC; sl_loop_rec_bars = 0; sl_loop_n = 0; sl_loop_bars = 0; sl_loop_countin = 0; }
    } else if (sl_loop_state == SL_LOOP_REC) {
        sl_loop_rec_bars++;
        if (sl_loop_rec_bars >= 8u || (sl_loop_stop && sl_loop_rec_bars >= sl_loop_stop)) {
            if (!sl_loop_n) sl_loop_state = SL_LOOP_OFF;   /* nothing played: nothing to loop */
            else { sl_loop_bars = sl_loop_rec_bars; sl_loop_state = SL_LOOP_PLAY; sl_loop_at = 0; SL_LOG("L %u %u %u\n", sl_loop_bars, sl_bar_blocks, sl_loop_n); }
            sl_loop_stop = 0;
        }
    } else if (sl_loop_state == SL_LOOP_PLAY && sl_loop_bars) sl_loop_at = (uint8_t)((sl_loop_at + 1u) % sl_loop_bars);
    d.block = sl_bar_block; d.bar_blocks = sl_bar_blocks; d.rec = sl_loop_state == SL_LOOP_REC; d.pad = 0;
    d.base = (uint16_t)((sl_loop_state == SL_LOOP_REC ? sl_loop_rec_bars : sl_loop_at) * SL_LOOP_RES);
    SL_LOCK(); sl_db[sl_db_n & 3u] = d; sl_db_n = sl_db_n + 1u; SL_UNLOCK();
}
static void sl_loop_step(uint32_t s)         /* the conductor, each sixteenth: the count-in's clicks, the loop's notes */
{
    if (sl_loop_state == SL_LOOP_ARMED && sl_loop_count == 1u && s % 4u == 0u) {
        sl_ev e = {0};                                     /* a click to the speakers on each beat still ahead */
        sl_loop_countin = (uint8_t)((16u - s) / 4u);
        e.trk = SL_TRK_CLICK; e.note = (uint8_t)(sl_loop_countin == 1u); e.at = sl_at(0.0);
        sl_queue(e);
    }
    if (sl_loop_state == SL_LOOP_PLAY && sl_loop_bars) {
        uint32_t i, a = sl_loop_at * SL_LOOP_RES + s * (SL_LOOP_RES / 16u), b = a + SL_LOOP_RES / 16u;
        for (i = 0; i < sl_loop_n; i++)
            if (sl_loop_ev[i].pos >= a && sl_loop_ev[i].pos < b)
                sl_play_at(SL_TRK_MEL, sl_root, sl_snap((double)sl_loop_ev[i].cents), sl_loop_ev[i].vel,
                           sl_bar_block + (sl_loop_ev[i].pos - sl_loop_at * SL_LOOP_RES) * sl_bar_blocks / SL_LOOP_RES,
                           sl_gate_blocks ? sl_gate_blocks : 151u);
    }
}

/* THE ARP (the ARP button and page, Flah 2026-11-25: "a page with four dedicated knobs ... arpeggiated chords on and off
 * with the toggle of the arp button itself"; asked: the BAND'S CHORDS are arpeggiated). On, the chords part plays the
 * chord it would have stabbed one note at a time, running through the bar: the keyboard player's voicing as the band
 * leads it (sl_band.padv, a new one each bar), low to high, over OCTAVES, in a PATTERN, at a RATE, each note GATE of its
 * slot long. The arp keeps its place across bars, so a pattern flows through the chord changes. Our own, not SLOOP's
 * (that one runs on held keys only and drops the fine pitch a microtonal scale needs). */
enum { SL_ARP_UP, SL_ARP_DOWN, SL_ARP_UPDOWN, SL_ARP_RANDOM, SL_ARP_NPAT };
static const char *const SL_ARP_PAT_NAME[SL_ARP_NPAT] = {"up", "down", "up+down", "random"};
#define SL_ARP_NRATE 5u
static const struct { const char *name; uint8_t per_beat; } SL_ARP_RATE[SL_ARP_NRATE] = {
    {"1/4", 1}, {"1/8", 2}, {"1/8 3", 3}, {"1/16", 4}, {"1/16 3", 6},
};
static uint8_t sl_arp_on, sl_arp_pat = SL_ARP_UPDOWN, sl_arp_rate = 1, sl_arp_oct = 2, sl_arp_gate = 60;   /* gate: % of its slot */
static uint32_t sl_arp_i, sl_arp_seed = 0x2468ACE1u;
/* the MELODY's fader while the arp plays it, by rate (fader steps): an arp is a note every slot, a hand's melody a few a
 * bar. 2026-12-01, Flah: "turning on the arpeggiator, it gets so fucking loud, you can't even hear shit ... bring the
 * melody when it's in arp mode down to negative seven dB". Measured (slimehost, pop, 32 bars, up+down, 2 octaves, gate 60%,
 * the arp alone): untrimmed it sat 2.1 (1/4) .. 7.6 (1/16 3) LU over the melody's own level (-22.4 LUFS) and drove the
 * master's limiter, which pulled the chords and the bass down under it; a step is 0.5 dB below level ~85. With these each
 * rate lands at -23 LUFS (levels.sh's arp rows). (The chords' arp trim of round 2 went with the arp.) */
#ifdef SL_SAB_ARPLOUD
static const int8_t SL_ARP_TRIM[SL_ARP_NRATE] = {0, 0, 0, 0, 0};       /* (sabotage: the arp untrimmed; levels.sh's arp rows must fail) */
#else
static const int8_t SL_ARP_TRIM[SL_ARP_NRATE] = {-12, -16, -19, -21, -23};
#endif
/* the tones it walks: the voicing, sorted, over the octaves */
static void sl_arp_step(uint32_t s, double step_ms);   /* (the arp on the melody: after the scales, below) */
/* RANDOMIZE (LFO, Flah 2026-12-01: "rework LFO into a randomization inserter ... it should be musical and not drastic
 * changes ... feel like it was played in by hand"). LFO turns it on and off; four amounts, 0..100 (0: nothing changes):
 *   SHAPES  portals pop at uneven times, walls break sooner, now and then a wall vanishes for a bar, the shape changes
 *   HANDS   the band's bass, chords and the arp played by a person: up to 12 ms early or late, velocity +-20
 *   DRUMS   a drummer's touch on the hats, ride, percussion and ghost snares: ghost notes, off-beats lean late, a hit
 *           dropped or played on its kin (hat / ride, side stick / ghost snare, the toms, the congas), velocity +-18;
 *           every kick, every main snare and the crash stay where they are (velocity +-5); the swing wanders round the
 *           knob's
 *   CHORDS  the voicing: a note flipped an octave (an inversion), an added 9th on a chord where the scale has one
 * Every draw comes from its own xorshift, so a knob at 0 draws nothing and changes nothing (host: rand-check). */
static volatile uint8_t sl_rand_on;                    /* LFO: randomize on */
static uint8_t sl_rnd[4];                              /* its amounts, 0..100: shapes, hands, drums, chords */
static uint32_t sl_rand_stat[6];                       /* drums dropped, swapped, ghosts; chords inverted, 9ths; walls gone (checks) */
enum { SL_R_SHAPES, SL_R_HANDS, SL_R_DRUMS, SL_R_CHORDS };
static uint32_t sl_rnd_s = 0x9E3779B9u;
static float sl_rnd01(void) { sl_rnd_s ^= sl_rnd_s << 13; sl_rnd_s ^= sl_rnd_s >> 17; sl_rnd_s ^= sl_rnd_s << 5; return (float)(sl_rnd_s >> 8) * (1.0f / 16777216.0f); }
#ifdef SL_SAB_LEAK
static float sl_ramt(int k) { (void)k; return 0.1f; }   /* (sabotage: randomness with every amount at 0) */
#else
static float sl_ramt(int k) { return sl_rand_on ? (float)sl_rnd[k] * 0.01f : 0.0f; }   /* 0..1 */
#endif
#ifndef SL_SAB_HANDMS
#define SL_SAB_HANDMS 12.0f                            /* (the hands' spread, ms; a sabotage build widens it) */
#endif
static float sl_rsign(void) { return sl_rnd01() * 2.0f - 1.0f; }
/* the backbone: never moved, dropped or swapped (Flah 2026-12-01: "make sure ... it isnt removing key components like bass
 * drum and main snare placement, but some variation in the hi hats and ghost notes around kit are acceptable and
 * encouraged"): EVERY kick, every snare played as a main hit (velocity 60+), and the crash. Its velocity moves +-5 at
 * most. What is left to play with: the hats, the ride, the percussion, the ghost snares */
static int sl_drum_strong(int note, int vel)
{
#ifdef SL_SAB_BACKBONE
    (void)note; (void)vel; return 0;                 /* (the sabotage build: rand-check.sh must go red) */
#endif
    if (note == 35 || note == 36) return 1;                           /* the bass drum, wherever it is */
    if (note == 38 || note == 40) return vel >= 60;                   /* the main snare (a soft one is a ghost) */
    return note == 49 || note == 57;                                  /* a crash marks something */
}
static int sl_drum_kin(int note)                     /* a weak hit's neighbour in the kit */
{
    switch (note) { case 42: return 51; case 51: return 42; case 37: return 38; case 38: return 37;
                    case 45: return 50; case 50: return 45; case 63: return 64; case 64: return 63; default: return note; }
}
static void sl_band_step(double step_ms)
{
    uint32_t s = sl_step % 16u;
    int i;
    if (s == 0) {
        if (sl_reform_at_bar && sl_reform_fn) { sl_reform_at_bar = 0; sl_reform_fn(); }   /* the tank's grid restarts here */
        {   /* the drummer's tempo and the Human groove's breath (the site: 0.5 + 0.5 sin(t * 0.08) with the slime on, else 0.6) */
            double t = (double)sl_clock * CTL / FS;
            sl_band.step_ms = step_ms / (1.0 + ((sl_step % 2u == 0u) ? sl_tank.s.swing * 0.5 : 0.0));   /* (the unswung 16th) */
            sl_band.bpm = (double)song.g[G_BPM];
            double ph = t * 0.08 - 6.283185307179586 * floor(t * 0.08 / 6.283185307179586);   /* (one turn: libm's fast path) */
            sl_band.swmod = sl_band.journey > 0 ? 0.5 + 0.5 * sin(ph) : 0.6;
        }
        sl_band.hand_deg = sl_hand_deg();
        sh_band_next_bar(&sl_band, sl_tank.s.scale, &sl_bar);
        sh_tank_set_chord(&sl_tank, sl_band.chord, sl_band.next);   /* (the tank sings over the band's chord: sing.h) */
        if (sl_band.cm_cur >= 0) { double a[5], z[5]; int n = sh_band_chart_tones(&sl_band, 0, a), m = sh_band_chart_tones(&sl_band, 1, z); sh_tank_set_tones(&sl_tank, a, n, z, m); }
        sl_stat.bars++;
        if (sl_bar.fill) sl_stat.fills++;
        if (sl_bar.key_moved) {                            /* the key journey: a fifth up or down, kept in 52..64 */
            int nr = sl_root + ((sl_band.bar / 7u) % 2u ? 7 : -7);
            while (nr < 52) nr += 12;
            while (nr > 64) nr -= 12;
            sl_root = nr;
        }
        SL_LOG("B %u %d %d %d %d\n", sl_band.bar - 1u, sl_bar.chord, sl_root, sl_bar.key_moved, sl_band.kit);   /* (the key this bar plays in) */
        sl_loop_downbeat();
    }
    sl_loop_step(s);
    if (sl_drums_on) {
        float dr = sl_ramt(SL_R_DRUMS);
        int snare_here = 0;
        for (i = 0; i < sl_bar.nd; i++)
            if (sl_bar.drum[i].step == s) {
                sl_ev e = {0};
                int note = sl_bar.drum[i].note, vel = sl_bar.drum[i].vel;
                double nudge = sl_bar.drum[i].nudge;
                if (note == 38 || note == 37) snare_here = 1;
                if (dr > 0.0f && !sl_drum_strong(note, vel)) {            /* a drummer's touch on the weak hits */
                    if (sl_rnd01() < 0.12f * dr && (s & 1u)) { sl_rand_stat[0]++; SL_LOG("QX %u %u %u\n", sl_band.bar, s, note); continue; }   /* an off-16th left out */
                    if (sl_rnd01() < 0.12f * dr) { note = sl_drum_kin(note); sl_rand_stat[1]++; }
                    vel += (int)(sl_rsign() * 18.0f * dr);
                    nudge += (s & 1u) ? (double)(sl_rnd01() * 9.0f * dr) : (double)(sl_rsign() * 3.0f * dr);   /* off-beats lean late */
                } else if (dr > 0.0f) vel += (int)(sl_rsign() * 5.0f * dr);
                e.trk = SL_TRK_DRUM; e.note = (uint8_t)note; e.vel = (uint8_t)clamp(vel, 1, 127); e.at = sl_at(nudge);
                SL_LOG("QD %u %u %u %d %u %d %.2f %.2f\n", sl_band.bar, s, sl_bar.drum[i].note, note, sl_bar.drum[i].vel, (int)e.vel, sl_bar.drum[i].nudge, nudge);
                sl_queue(e);
                sl_stat.drum_hits++;
            }
        if (dr > 0.0f && (s & 1u) && !snare_here && sl_rnd01() < 0.07f * dr) {   /* a ghost on the snare, soft */
            sl_ev e = {0};
            e.trk = SL_TRK_DRUM; e.note = 38; e.vel = (uint8_t)(18 + (int)(sl_rnd01() * 16.0f)); e.at = sl_at((double)(sl_rnd01() * 6.0f));
            SL_LOG("QG %u %u %u\n", sl_band.bar, s, e.vel);
            sl_queue(e); sl_rand_stat[2]++;
        }
    }
    if (sl_band_on) {
        float hr = sl_ramt(SL_R_HANDS), cr = sl_ramt(SL_R_CHORDS);
        for (i = 0; i < sl_bar.nb; i++)
            if (sl_bar.bass[i].step == s) {
                double nudge = sl_bar.bass[i].nudge; int vel = sl_bar.bass[i].vel;
                if (hr > 0.0f) { nudge += (double)(sl_rsign() * SL_SAB_HANDMS * hr); vel += (int)(sl_rsign() * 20.0f * hr); }
                SL_LOG("QB %u %u %u %d %.2f %.2f\n", sl_band.bar, s, sl_bar.bass[i].vel, vel, sl_bar.bass[i].nudge, nudge);
                sl_play_at(SL_TRK_BASS, sl_bass_root(), sl_bar.bass[i].cents, vel, sl_at(nudge), sl_ms_to_block(step_ms * sl_bar.bass[i].len * 0.95 * sl_bar.bass[i].gate));   /* (gate: the bounce, band.c) */
                sl_stat.bass_notes++;
            }
        if (sl_arp_on) sl_arp_step(s, step_ms);            /* (the arp: the melody's, 2026-12-01; the chords play as written) */
        {   /* the chords: as written, or a player's voicing (CHORDS) */
            int lo = -1, hi = -1, flip = -1, add9 = 0;
            for (i = 0; i < sl_bar.nc; i++) if (sl_bar.comp[i].step == s) {
                if (lo < 0 || sl_bar.comp[i].cents < sl_bar.comp[lo].cents) lo = i;
                if (hi < 0 || sl_bar.comp[i].cents > sl_bar.comp[hi].cents) hi = i;
            }
            if (cr > 0.0f && lo >= 0 && lo != hi) {
                if (sl_rnd01() < 0.3f * cr) { flip = sl_rnd01() < 0.5f ? lo : hi; sl_rand_stat[3]++; }   /* an inversion: one voice an octave over */
                if (sl_rnd01() < 0.25f * cr) add9 = 1;
            }
            for (i = 0; i < sl_bar.nc; i++)
                if (sl_bar.comp[i].step == s) {
                    double cents = sl_bar.comp[i].cents, nudge = sl_bar.comp[i].nudge; int vel = sl_bar.comp[i].vel;
                    if (i == flip) cents += i == lo ? 1200.0 : -1200.0;
                    if (hr > 0.0f) { nudge += (double)(sl_rsign() * 10.0f * hr); vel += (int)(sl_rsign() * 16.0f * hr); }
                    SL_LOG("QC %u %u %.0f %.0f %u %d %.2f %.2f\n", sl_band.bar, s, sl_bar.comp[i].cents, cents, sl_bar.comp[i].vel, vel, sl_bar.comp[i].nudge, nudge);
                    sl_play_at(SL_TRK_COMP, sl_root, cents, vel, sl_at(nudge), sl_ms_to_block(step_ms * sl_bar.comp[i].len));
                    sl_stat.comp_notes++;
                }
            if (add9) {   /* the 9th over the chord's root, where the scale has a whole step there */
                const sh_scale *sc = sl_tank.s.scale;
                if (sc && sc->n == 7) {
                    int d = ((sl_bar.chord % 7) + 7) % 7;
                    double r = sc->cents[d], nine = sc->cents[(d + 1) % 7] + (d + 1 >= 7 ? 1200.0 : 0.0);
                    if (nine - r > 150.0 && nine - r < 250.0) {
                        sl_play_at(SL_TRK_COMP, sl_root, nine + 1200.0, sl_bar.comp[lo].vel * 3 / 4, sl_at(sl_bar.comp[lo].nudge), sl_ms_to_block(step_ms * sl_bar.comp[lo].len));
                        sl_rand_stat[4]++; SL_LOG("Q9 %u %u %.0f %.0f\n", sl_band.bar, s, r, nine);
                    }
                }
            }
        }
    }
}

/* THE PICTURE ON THE SOUND'S TIME (Flah 2026-11-20: "we want each note bounce to be on time with the sound output").
 * The tank runs ahead of the speaker: the conductor plans SL_AHEAD_BLOCKS (45 ms) ahead and a note sounds SL_LAT_BLOCKS
 * (30 ms) after its grid time, so the screen showed a bounce ~75 ms before it was heard. Each physics tick keeps its
 * pose here (the balls, the walls' turn, their flashes), stamped with the audio block its sounds play at; the screen
 * draws the pose of what the speaker is playing (slime_ui.c), not the plan. */
#define SL_POSE_N 12u                         /* 12 ticks: 200 ms, more than the 75 ms lead and a slow frame */
typedef struct { uint32_t id; float x, y, z; uint8_t warp; } sl_tpose_ball;
typedef struct { uint32_t at; float rot, mo_k; uint8_t nb, n; sl_tpose_ball b[SH_BALLCAP]; float flash[SH_MAXWALLS]; } sl_tpose_t;   /* mo_k: a reshape's glide */
static sl_tpose_t sl_tpose[SL_POSE_N];
static volatile uint32_t sl_pose_w;           /* poses written (the newest: sl_pose_w - 1) */
static void sl_pose_push(uint32_t at)
{
    sl_tpose_t *p = &sl_tpose[sl_pose_w % SL_POSE_N];
    int i;
    p->at = at; p->rot = (float)sl_tank.rot; p->mo_k = (float)sl_tank.mo_k; p->nb = (uint8_t)sl_tank.nb; p->n = (uint8_t)sl_tank.n;
    for (i = 0; i < sl_tank.nb && i < SH_BALLCAP; i++) {
        const sh_ball *b = &sl_tank.balls[i];
        p->b[i].id = b->id; p->b[i].x = (float)b->x; p->b[i].y = (float)b->y; p->b[i].z = (float)b->z; p->b[i].warp = (uint8_t)b->warp;
    }
    for (i = 0; i < sl_tank.n && i < SH_MAXWALLS; i++) p->flash[i] = (float)sl_tank.walls[i].flash;
    sl_pose_w++;
}

/* THE CONDUCTOR: one control block of music at block sl_sim (ahead of the audio clock): the band's sixteenths, the
 * tank's ticks, every note queued for its block. The main loop runs it (slime_schedule); the host bench too. */
static void slime_block(void)
{
    const double block_ms = CTL * 1000.0 / FS;
    double now_ms = (double)sl_blocks * block_ms, bpm = (double)song.g[G_BPM];
    while (sl_step_left <= 0.0) {                          /* the band, a sixteenth at a time (the tank's swing) */
        double len, sw;
        if (sl_step % 16u == 0u) sl_tank.s.swing = sl_swing_want;   /* (a new swing at the bar line only: sl_swing_want) */
        len = 15000.0 / bpm; sw = sl_tank.s.swing;
        if (sw > 0.01) len *= (sl_step % 2u == 0u) ? 1.0 + sw * 0.5 : 1.0 - sw * 0.5;
        sl_band_step(len);
        if (sl_blocks == 0) now_ms = 0.0;                  /* (a reform just restarted the tank's clock) */
        sl_step_left += len;
        sl_step++;
    }
    while ((double)sl_ticks * SH_FIXED <= now_ms) {
        double tick_ms = (double)sl_ticks * SH_FIXED;
#ifdef SL_DEVICE
        uint32_t tk0 = fm1_ticks();
#endif
        int k, nh = sh_tank_tick(&sl_tank, tick_ms, bpm, 1);
#ifdef SL_DEVICE
        {   /* the tick's cost on the chip (emu-check.sh reads it): the worst, the goo's size then, the running sum */
            uint32_t us = (fm1_ticks() - tk0) / FM1_TICKS_PER_US;
            sl_tick_us_sum += us; sl_tick_n++;
            if (us > sl_tick_us_max) { sl_tick_us_max = us; sl_tick_goo_at_max = (uint32_t)sl_tank.goo.n; }
        }
#endif
        for (k = 0; k < nh; k++) {
            const sh_hit *h = &sl_tank.hits[k];
            sl_ev e = {0};
            int note, fine;
            sl_split(h->cents, &note, &fine);
            e.trk = SL_TRK_MEL; e.note = (uint8_t)clamp(note, 0, 127); e.fine = (int16_t)fine;
            e.vel = (uint8_t)clamp((int)((float)(h->pane ? h->vel / 2 : h->vel) * (1.0f - SL_SOFTEN * sl_wash) + 0.5f), 1, 127);   /* (softer in the liquid) */
            e.at = sl_at(h->sound_ms - now_ms); e.hold = sl_gate_blocks;   /* (a note on the grid line just passed: before now, still to come for the speaker) */
            sl_stat.hits++;
            if (sl_mel_on) sl_queue(e);
        }
        if (tick_ms >= sl_next_bar_ms) {
            float sh = sl_ramt(SL_R_SHAPES);
            sh_tank_on_bar(&sl_tank); sl_next_bar_ms += 240000.0 / bpm;
            if (sh > 0.0f) {                               /* RANDOMIZE, SHAPES: the portals' stays uneven, now and then a wall gone a bar */
                int hold = 16 + (int)(sl_rsign() * 10.0f * sh);
                sl_tank.s.worm_hold = hold < 4 ? 4 : hold;
                if (sl_tank.n > 3 && sl_rnd01() < 0.15f * sh && sh_tank_open_wall(&sl_tank, (int)(sl_rnd01() * (float)sl_tank.n) % sl_tank.n, tick_ms, 4.0)) { sl_rand_stat[5]++; SL_LOG("QW %u\n", sl_band.bar); }
            }
        }
        sl_pose_push(sl_sim + SL_LAT_BLOCKS - (uint32_t)((now_ms - tick_ms) / block_ms));   /* (when this tick's notes sound) */
        sl_ticks++;
    }
    sl_step_left -= block_ms;
    sl_blocks++;
    sl_sim++;
}
/* the conductor catches up to `ahead` blocks past the audio clock (never further back than now: after a stop or a long
 * stall it picks up from now, at the same place in the bar, rather than playing every missed note at once) */
static void slime_schedule(uint32_t ahead)
{
    uint32_t now = sl_clock;
    if ((int32_t)(sl_sim - now) < 0) sl_sim = now;
    while ((int32_t)(sl_sim - (now + ahead)) < 0)
        slime_block();
}
/* THE AUDIO SIDE, once per control block in the audio interrupt: what is due sounds, what has rung is let go */
static void slime_play_block(void)
{
    uint32_t i;
    for (i = 0; i < SL_NQ; i++)                            /* note-offs first: the same key may come straight back */
        if (sl_off_q[i].on && (int32_t)(sl_clock - sl_off_q[i].at) >= 0) {
            sl_off_fire(&sl_off_q[i]);
            sl_off_q[i].on = 0;
        }
    for (i = 0; i < SL_NQ; i++)
        if (sl_on_q[i].on && (int32_t)(sl_clock - sl_on_q[i].at) >= 0 && (sl_on_q[i].trk >= SL_TRK_CLICK || !sl_busy(sl_on_q[i].trk))) {
            sl_ev e = sl_on_q[i], off;
            int32_t late = (int32_t)(sl_clock - e.at);
            if (late > 1) {     /* (one block, 0.73 ms, is the clock's own grain) */
                sl_stat.late++; if (late > sl_stat.worst_late_blocks) sl_stat.worst_late_blocks = late; }
            sl_on_q[i].on = 0;
            if (e.trk == SL_TRK_DRUM) {
                sl_drum_hit(e.note, e.vel); sl_stat.drums_played++; SL_LOG("D %u %u\n", sl_clock, e.note);
                off = e; off.trk = SL_TRK_MOFF; off.at = sl_clock + 69u;   /* (a drum hit's MIDI note: 50 ms long) */
                if ((off.mch = sl_mo_on(SL_TRK_DRUM, e.note, e.vel, 0)) != 0) sl_push_off(off);
                continue;
            }
            if (e.trk == SL_TRK_CLICK) { click_on(e.note); SL_LOG("C %u %u\n", sl_clock, e.note); continue; }
            sl_note_on(e.trk, e.note, e.vel, e.fine);
            SL_LOG("N %u %u %u %d\n", sl_clock, e.trk, e.note, e.fine);
            off = e; off.at = sl_clock + e.hold;
            off.mch = sl_mo_on(e.trk, e.note, e.vel, e.fine);
            sl_push_off(off);
        }
    sl_clock++;
}

/* Levels. Targets are the web app's own (_dev/dev-mix.js, _docs/research/2026-11-04-mix-levels.md): the whole mix
 * -21..-15 LUFS (the site sits at -18.8), peaks under -0.9 dBFS; drums at least 6 LU under the melody, the bass 3..10
 * under, the chords at least 3 under, the melody at least 1 LU over the whole band. Found by measuring (check-host.sh). */
#ifndef SL_MEL_LEVEL
#define SL_MEL_LEVEL 98                 /* (104 until 2026-11-25, Flah: "the melody even with all at 0db mixer is just so fucking loud
                                         * ... jarring compared to other elements": 3 dB down. A hand's keys play at 100, louder than
                                         * the bench's stand-in melody, so the melody heard sat higher than levels.sh measured) */
#define SL_BASS_LEVEL 73          /* measured: 4.2..7.8 LU under the melody (levels.sh); 76 until 2026-11-25: the funk bass (its
                                   * octave pops, accents and re-plucked staccato) came out ~1.5 LU louder */
#define SL_COMP_LEVEL 70          /* measured: at 80 the chords were only 0.9..2.2 LU under the melody (the rule: >= 3) */
#endif
/* per rhythm, as the site's KIT_DB: the drums' level (G_DRLVL is a linear gain, 28 put pop 8.7 LU under the melody),
 * aimed at ~8.5 LU under (bossa, jazz, the soft kits: ~10), and the bass in fader steps (~0.45 dB each).
 * Order: pop rock disco bossa jazz samba conga march chip beep industrial. Measured 2026-11-16: at 28 for all, jazz's
 * drums sat 16.4 under (barely there), march / chip 11.3, industrial 7.1; jazz's sparse bass 10.6 (the rule: <= 10). */
static const uint8_t SL_KIT_DRLVL[11] = {28, 28, 26, 28, 92, 31, 31, 38, 39, 28, 24};   /* (2026-11-16, humanize on: jazz's feel took its drums to 14.7 under, bossa's to 11.1;
                                             * 2026-11-18, the drum bus: bossa 29 -> 28, 8.8 LU under, the soft kits' rule is 9) */
static const int8_t SL_KIT_BASS[11] = {0, 0, -3, 0, 3, 0, 0, -2, -2, -4, 0};   /* (2026-11-25: disco and beep under the rules since
                                             * the site's drums came, and BIG MONO's pluck sits louder in beep's busy line) */
/* the site's drums: each kit down this many half dB on the FM-1 (disco's drums were 5.9 LU under the melody: the rule is 6;
 * jazz's 8.1 once the melody came down 2026-11-25: the soft kits' rule is 9) */
static const uint8_t SL_SD_KIT_DOWN[11] = {0, 0, 3, 0, 3, 0, 0, 0, 0, 0, 0};
/* the chords, by rhythm, in fader steps (disco's chord part is its busiest: its band sat 0.7..0.8 LU under the melody) */
static const int8_t SL_KIT_COMP[11] = {0, 0, -2, 0, 0, 0, 0, 0, 0, 0, 0};
/* the site's drums (slime_drums.c): one level for every kit, the pop kit's; each kit's own is the site's KIT_DB after the glue */
#ifndef SL_SD_DRLVL
#define SL_SD_DRLVL 74                  /* (79 until 2026-11-25: the melody came down, the drums by ~0.6 dB with it) */
#endif
static uint8_t sl_mute[4], sl_solo[4];       /* the MIXER's mutes and solos (melody, bass, chords, drums): a solo silences the
                                             * parts not soloed, as a DAW's does */
static int8_t sl_mix[4];                    /* the MIX page: each part against its measured level, in fader steps (~0.5 dB);
                                             * SL_MIX_OFF and below: that part off */
#define SL_MIX_OFF (-40)
/* THE DRUM BUS, as the site's (index.html initDrums): every kit through a light glue compressor (threshold -16 dB,
 * 3.2:1, knee 8 dB, attack 4 ms, release 120 ms), a touch of body (+2.2 dB at 180 Hz, Q 0.7) and the presence dip
 * (-8.5 dB at 3.8 kHz, Q 0.8: the drums under the melody where the ear is most sensitive, the site's research item 6).
 * The site's threshold sits a fixed distance under each kit's own peak on its bus (measured 2026-11-18 in the browser:
 * pop's bus peaks at -9.3 dBFS, so -16 is 6.7 dB under it; its compressor then takes 1.8 dB off the loudest hit, 0.2 dB
 * at the median). Here each kit's threshold is that same distance under the kit's own peak on this bus (SL_GLUE_THR:
 * measured with slimehost glue), and it follows the drums' fader, so the glue does the same work at any level.
 * SLOOP's fx.c mix_drums calls it on the drum track's block (patch_sloop.py), left / right and the two sends. */
typedef struct { float b0, b1, b2, a1, a2, z1[2], z2[2]; } sl_biq;
static sl_biq sl_dbody, sl_dpres;
static float sl_glue_gr;                     /* the gain reduction now (dB, <= 0) */
static uint8_t sl_drum_bus_on = 1, sl_bus_init;
static float sl_pres_db = -8.5f;             /* the presence dip (slimehost SL_NOPRES: 0, the sabotage) */
static float sl_glue_peak, sl_glue_worst;    /* (slimehost: the bus's peak in, the deepest reduction) */
static float sl_glue_scale = 1.0f;          /* (slimehost SL_GLUEMEAS: the threshold out of reach, to measure the peaks) */
/* the threshold at G_DRLVL 100 (mix units; 32767 = 0 dBFS), by kit (pop rock disco bossa jazz samba conga march chip beep
 * industrial): each kit's own peak on this bus at G_DRLVL 100 (slimehost SL_GLUEMEAS: +2.5 +1.9 +4.6 +4.0 -2.8 +4.8 -0.7
 * +3.4 +2.8 -0.2 +2.8 dBFS), less the site's distance from its peak to -16 (-16 less the site's bus peaks: -9.3 -6.2
 * -7.5 -10.1 -15.6 -9.3 -13.6 -9.1 -13.1 -15.7 -6.8 dBFS, measured in the browser 2026-11-18) */
static const float SL_GLUE_THR[11] = {20111, 13196, 21011, 26178, 22565, 26178, 27200, 21774, 32504, 30827, 15665};
/* (conga by that rule, 23011, took 1.5 dB off its loudest hit against the site's 0.5: its peak here is a different hit;
 *  raised 1.45 dB, 3.2:1 takes 0.69 dB a dB over, to the site's reduction) */
static void sl_peq(sl_biq *q, float f0, float gain_db, float Q)   /* RBJ cookbook peaking EQ */
{
    float A = powf(10.0f, gain_db / 40.0f), w = 2.0f * 3.14159265f * f0 / (float)FS, al = sinf(w) / (2.0f * Q), c = cosf(w), a0 = 1.0f + al / A;
    q->b0 = (1.0f + al * A) / a0; q->b1 = -2.0f * c / a0; q->b2 = (1.0f - al * A) / a0; q->a1 = -2.0f * c / a0; q->a2 = (1.0f - al / A) / a0;
    q->z1[0] = q->z1[1] = q->z2[0] = q->z2[1] = 0.0f;
}
static float sl_biq_run(sl_biq *q, int ch, float x)   /* transposed direct form II */
{
    float y = q->b0 * x + q->z1[ch];
    q->z1[ch] = q->b1 * x - q->a1 * y + q->z2[ch];
    q->z2[ch] = q->b2 * x - q->a2 * y;
    return y;
}
/* dB in and out without libm in the audio path (libm's powf / log10f live in flash: on core 1, in fm1-emu STRICT, the
 * bus with them took the audio interrupt's worst half from 60% to 73% of its deadline). log2 from the float's exponent
 * and a quadratic on its mantissa (within 0.03 dB), 2^x from the exponent and a cubic (within 0.05 dB) */
static float sl_log2(float x)
{
    union { float f; uint32_t u; } a;
    float m;
    int e;
    a.f = x; e = (int)((a.u >> 23) & 255u) - 128; a.u = (a.u & 0x7FFFFFu) | 0x3F800000u; m = a.f;   /* (the quadratic is 1 + log2 m) */
    return (float)e + (-0.34484843f * m + 2.02466578f) * m - 0.67487759f;
}
static float sl_exp2(float x)
{
    union { float f; uint32_t u; } a;
    int i = (int)(x < 0.0f ? x - 1.0f : x);
    float f = x - (float)i;
    if (i < -126) return 0.0f;
    a.u = (uint32_t)(i + 127) << 23;
    return a.f * (1.0f + f * (0.69314718f + f * (0.24022651f + f * 0.05550411f)));
}
#define SL_DB2G(db) sl_exp2((db) * 0.16609640f)   /* 10^(dB/20) */
#include "slime_drums.c"                  /* the site's drum recipes (dHit), played on the drum track */
/* the site's glue on the site's drums: each kit's threshold where the site's sits under its own loudest hit (the site's
 * bus peaks above, -16 less them), from each kit's peak on this bus at G_DRLVL 100 (slimehost SL_GLUEMEAS, 2026-11-20) */
#ifndef SD_GLUE_TABLE
#define SD_GLUE_TABLE 19245, 6719, 12143, 10088, 36084, 17152, 13422, 14481, 25137, 22326, 5349   /* (peaks at G_DRLVL 79: +0.0 -6.0 -2.2 -6.4 -0.8 -1.0 -7.4 -2.2 -1.5 -5.1 -8.6 dBFS) */
#endif
static const float SD_GLUE_THR[11] = {SD_GLUE_TABLE};
static void sl_drum_hit(uint32_t note, uint32_t vel)   /* every drum hit: the band, MIDI channel 10, the bench */
{
#ifdef SL_WILD
    sw_part_ms[3] = fm1_ms | 1u;
#endif
    if (!sl_sd_on) { drum_on(note, vel); return; }
    sd_queue_hit(note, vel);
    if (note == 36u) drums.kick = 1;                  /* SLOOP's DUCK: the band dips under the kick (the site's 0.7 for 120 ms) */
}
static void sl_drum_bus(int32_t *l, int32_t *r, int32_t *v, int32_t *d, uint32_t n)
{
    static uint32_t cn;
    static float ca, cr;                         /* the attack and release steps for a block of n (computed once) */
    static const float GK = 8.0f, GS = 1.0f / 3.2f - 1.0f;   /* the knee (dB), the slope over it (3.2:1) */
    float pk = 0.0f, over, want, g0, g1, step;
    uint32_t i;
    if (!sl_bus_init) { sl_bus_init = 1; sl_peq(&sl_dbody, 180.0f, 2.2f, 0.7f); sl_peq(&sl_dpres, 3800.0f, sl_pres_db, 0.8f); }
    if (n != cn) { cn = n; ca = 1.0f - expf(-(float)n / (FS * 0.004f)); cr = 1.0f - expf(-(float)n / (FS * 0.120f)); }
    for (i = 0; i < n; i++) {
        float a = (float)(l[i] < 0 ? -l[i] : l[i]), b = (float)(r[i] < 0 ? -r[i] : r[i]);
        if (a > pk) pk = a;
        if (b > pk) pk = b;
    }
    if (pk > sl_glue_peak) sl_glue_peak = pk;
    {   /* the static curve on this block's peak (a soft knee), then the attack / release on the reduction */
        float thr = (sl_sd_on ? SD_GLUE_THR[sl_band.kit % 11] : SL_GLUE_THR[sl_band.kit % 11]) * sl_glue_scale * (float)song.g[G_DRLVL] / 100.0f;
        over = pk > 1.0f && thr > 1.0f ? 6.02059991f * sl_log2(pk / thr) : -99.0f;
        want = 2.0f * over < -GK ? 0.0f : 2.0f * over > GK ? GS * over : GS * (over + GK / 2.0f) * (over + GK / 2.0f) / (2.0f * GK);
        g0 = SL_DB2G(sl_glue_gr);
        sl_glue_gr += (want - sl_glue_gr) * (want < sl_glue_gr ? ca : cr);
        if (sl_glue_gr < sl_glue_worst) sl_glue_worst = sl_glue_gr;
        g1 = SL_DB2G(sl_glue_gr);
        step = (g1 - g0) / (float)(n ? n : 1u);
    }
    for (i = 0; i < n; i++) {
        float g = g0 + step * (float)(i + 1u);
        l[i] = (int32_t)(sl_biq_run(&sl_dpres, 0, sl_biq_run(&sl_dbody, 0, (float)l[i])) * g);
        r[i] = (int32_t)(sl_biq_run(&sl_dpres, 1, sl_biq_run(&sl_dbody, 1, (float)r[i])) * g);
        v[i] = (int32_t)((float)v[i] * g);
        d[i] = (int32_t)((float)d[i] * g);
    }
}

static void slime_levels(void)
{
    int k = sl_band.kit % 11, p;
    static const uint16_t DB_Q12[17] = {4096, 3866, 3649, 3444, 3251, 3069, 2896, 2734, 2580, 2436, 2299, 2170, 2048, 1933, 1825, 1722, 1626};   /* -0.5 dB steps */
    trk[SL_TRK_MEL].p[P_LEVEL] = (int16_t)clamp(SL_MEL_LEVEL + sl_mix[0] + (sl_arp_on ? SL_ARP_TRIM[sl_arp_rate % SL_ARP_NRATE] : 0), 0, 127);
    trk[SL_TRK_BASS].p[P_LEVEL] = (int16_t)clamp(SL_BASS_LEVEL + SL_KIT_BASS[k] + sl_mix[1], 0, 127);
    trk[SL_TRK_COMP].p[P_LEVEL] = (int16_t)clamp(SL_COMP_LEVEL + SL_KIT_COMP[k] + sl_mix[2], 0, 127);
    {   /* the drums' level is a linear gain: their fader steps as ~0.5 dB, up to +6 dB */
        int32_t g = sl_sd_on ? SL_SD_DRLVL * DB_Q12[SL_SD_KIT_DOWN[k]] / 4096 : SL_KIT_DRLVL[k], m = sl_mix[3];
        if (m > 0) g = g * (m >= 12 ? 8192 : 4096 + m * 341) / 4096;
        else if (m < 0) { int32_t q = 4096; while (m < -16) { q = q * 1626 / 4096; m += 16; } g = g * (q * DB_Q12[-m] / 4096) / 4096; }
        song.g[G_DRLVL] = (int16_t)clamp(g, 0, 127);
    }
    for (p = 0; p < 4; p++) {                              /* off: the part's own mute */
        track_t *t = p == 3 ? TDRUM : &trk[p];
        int any = sl_solo[0] | sl_solo[1] | sl_solo[2] | sl_solo[3];
        t->p[P_MUTE] = sl_mix[p] <= SL_MIX_OFF || sl_mute[p] || (any && !sl_solo[p]);
#ifdef SL_WILD
        sw_part_off[p] = (uint8_t)(t->p[P_MUTE] != 0);
#endif
    }
}
/* the band's sounds (synthesized): the web's bass is a round body with a 2nd-5th harmonic layer so a small speaker
 * still carries it; its keyboard player plucks short chords */
static void sl_part_sound(uint32_t part, uint32_t i);
static void slime_band_sounds(void)
{
    sl_part_sound(SL_TRK_BASS, 0);                         /* BIG MONO */
    sl_part_sound(SL_TRK_COMP, 0);                         /* SMOOTH EP */
}

/* ------------------------------------------------------------------ the parts: sounds, mix, fx ---
 * Four parts, as the site's triangle mixer and studio mixer have them: the melody (the tank), the bass, the chords, the
 * drums. Each synth part picks from a short list of SLOOP's synthesized presets, level-matched by MEASUREMENT: every
 * entry's trim (half dB, into P_ED_FX on top of SLOOP's own) brings it to its part's default, measured alone over 24 bars
 * (2026-11-16, levels.sh's meter). Pads (GLASS PAD -40, WARM PAD -42, JAZZ ORGAN -39 LUFS against RHODES -26) never open
 * on the band's short chord stabs and are left out, as the site took its pad bed out. */
enum { SL_P_MEL, SL_P_BASS, SL_P_COMP, SL_P_DRUMS, SL_NPARTS };
static const char *const SL_PART_NAME[SL_NPARTS] = {"melody", "bass", "chords", "drums"};
typedef struct { uint8_t eng; int8_t trim; const char *name; } sl_snd;
#define SL_NMEL 13u
#define SL_NBASS 11u
#define SL_NCOMP 10u
static const sl_snd SL_MEL_SND[SL_NMEL] = {
    {1, 0, "KALIMBA"}, {1, 1, "MARIMBA"}, {1, 4, "GLOCKEN"}, {1, 5, "MUSIC BOX"}, {1, 3, "CELESTA"}, {1, 2, "HARP"},
    {1, 0, "FM PLUCK"}, {10, -2, "THUMB PNO"}, {2, -20, "SOFT KEYS"}, {3, 12, "GAME LEAD"},
    {9, -7, "SH TINE"}, {9, 0, "SH BELL"}, {9, 17, "SH HARP"},          /* FM6: slime_fm6.py */
    /* (re-trimmed 2026-11-25 once the melody came down 3 dB: the master limiter had been evening them out, measured
     * alone over 24 bars against KALIMBA's -22.64 LUFS: each within 0.3; SH HARP 2 dB more 2026-12-28, when the tank began to sing in the middle of its range) */
};
/* (2026-11-25) the first of each list is the part's sound at power-on: the bass a mono-synth pluck (BIG MONO), the chords
 * a smooth DX piano (SMOOTH EP, Flah: "the e piano sound of dx7, nice and smooth and chill"); the 80s synths after them
 * (DX BASS, POLY BRASS, DREAM STAB: patch_sloop.py, slime_fm6.py). SMOOTH EP takes SH TINE's place in the chords.
 * CHIP CHORD is gone (Flah 2026-11-25: "sounds fucking horrendous ... like a bunch of white noise on the lower notes"). */
static const sl_snd SL_BASS_SND[SL_NBASS] = {
    {0, 15, "BIG MONO"}, {9, 20, "DX BASS"}, {0, 1, "MONO BASS"}, {0, 2, "SUB BASS"}, {0, 3, "FUNK BASS"}, {0, 0, "SAW BASS"},
    {1, 0, "FM BASS"}, {1, 5, "BASS GTR"}, {2, -6, "CZ BASS"}, {3, 1, "GB BASS"}, {9, 31, "SH BASS"},
    /* (re-trimmed 2026-11-25 for the funk bass's short accented notes, alone over 24 bars against BIG MONO's -27.89) */
};
static const sl_snd SL_COMP_SND[SL_NCOMP] = {
    {9, 17, "SMOOTH EP"}, {1, 0, "RHODES"}, {1, 7, "DX RHODES"}, {1, 8, "WURLI"}, {1, 5, "M1 PIANO"}, {0, 12, "POLY BRASS"},
    {0, 16, "DREAM STAB"}, {6, 3, "80S POLY"}, {2, -10, "SOFT KEYS"}, {1, 4, "AFRO KEYS"},
};
static uint8_t sl_snd_of[3];                /* each synth part's sound, an index into its list */
static const sl_snd *sl_snd_entry(uint32_t part, uint32_t i)
{
    return part == SL_P_MEL ? &SL_MEL_SND[i % SL_NMEL] : part == SL_P_BASS ? &SL_BASS_SND[i % SL_NBASS] : &SL_COMP_SND[i % SL_NCOMP];
}
static uint32_t sl_snd_count(uint32_t part) { return part == SL_P_MEL ? SL_NMEL : part == SL_P_BASS ? SL_NBASS : SL_NCOMP; }

/* THE FX, per part (the FX page). The chain SLOOP already gives every part, as the community firmwares put it on a
 * panel (SLOOP / Felucca: FILTER, DIST, CHORUS / DELAY / REVERB sends and an INSERT; CoralFlower: filter, drive, chorus,
 * phaser, delay, reverb): six dials folded into the four knobs and two encoders that say what they do:
 *   FILTER  one knob, low-pass left .. open .. high-pass right (SLOOP's DJ filter, P_TFLT)
 *   DRIVE   the part's distortion (P_DIST); the drums have none, so theirs is PUNCH: the kick pumping the band (DUCK)
 *   ECHO    the send to the tempo delay; SPACE the send to the reverb (their time and size: the MIX page)
 *   CHARACTER + AMOUNT  the INSERT: chorus, phaser, flanger, crush, warm, fuzz, fold; AMOUNT moves its depth, its mix
 *           and its intensity together (a crush loses bits and sample rate at once; a chorus deepens and gets wetter) */
typedef struct { int8_t filt; uint8_t drive, echo, space, ctype, camt; int8_t pan; uint8_t pad; } sl_fx;   /* pan: -64..63 */
#define SL_NCHAR 8u
static const struct { const char *name; uint8_t it; } SL_CHAR[SL_NCHAR] = {   /* SLOOP's IT_ order: OFF SOFT HARD FOLD FUZZ CRUSH PHASER FLANGER CHORUS */
    {"off", 0}, {"chorus", 8}, {"phaser", 6}, {"flanger", 7}, {"crush", 5}, {"warm", 1}, {"fuzz", 4}, {"fold", 3},
};
#define SL_NFXP 14u
static const struct { const char *name; sl_fx fx; } SL_FXP[SL_NFXP] = {   /* filt drive echo space character amount */
    {"sound", {0, 0, 0, 0, 0, 0}},           /* (the sound's own sends, as its preset brought them: filled in at load) */
    {"dry", {0, 0, 0, 0, 0, 0}},
    {"room", {0, 0, 0, 40, 0, 0}},
    {"hall", {0, 0, 10, 85, 0, 0}},
    {"dub delay", {-18, 0, 70, 30, 0, 0}},
    {"slapback", {0, 10, 45, 15, 0, 0}},
    {"wide", {0, 0, 15, 35, 1, 80}},
    {"tape", {-10, 20, 20, 25, 1, 30}},
    {"phase", {0, 0, 0, 30, 2, 70}},
    {"jet", {0, 0, 10, 20, 3, 75}},
    {"lofi", {-24, 0, 10, 20, 4, 70}},
    {"telephone", {20, 30, 0, 10, 5, 40}},   /* (38 / 45 / 60 took the drums 12.7 dB down; 26 / 45 still 6.2) */
    {"underwater", {-46, 0, 30, 60, 2, 50}},
    {"crunch", {6, 70, 0, 15, 6, 55}},
};
static sl_fx sl_fxs[SL_NPARTS];
static uint8_t sl_fxp[SL_NPARTS];           /* each part's last fx preset (0: the sound's own) */

/* the INSERT's three values and its mix from one AMOUNT (0..127), by the kind of character */
static void sl_insert_of(uint32_t ch, uint32_t a, int16_t *p)
{
    uint32_t it = SL_CHAR[ch % SL_NCHAR].it;
    p[P_ITYPE] = (int16_t)(a ? it : 0u);
    if (it == 5u) {                                        /* CRUSH: fewer bits and a lower rate together */
        p[P_IA] = (int16_t)(127 - a * 108 / 127);           /* 16 bits .. 3 */
        p[P_IB] = (int16_t)(127 - a * 80 / 127);            /* 44 k .. ~2 k */
        p[P_IC] = 96; p[P_IMIX] = 127;
    } else if (it >= 6u) {                                 /* PHASER / FLANGER / CHORUS: deeper and wetter together */
        p[P_IA] = (int16_t)(it == 8u ? 30 : 44);            /* a slow sweep */
        p[P_IB] = (int16_t)a;
        p[P_IC] = (int16_t)(it == 7u ? a * 3 / 5 : a / 4);  /* the flanger's jet, a touch of feedback elsewhere */
        p[P_IMIX] = (int16_t)(40 + a * 87 / 127);
    } else if (it) {                                       /* WARM / FUZZ / FOLD: more drive, the level held */
        p[P_IA] = (int16_t)a; p[P_IB] = 96; p[P_IC] = (int16_t)(96 - a / 12); p[P_IMIX] = 127;   /* (a / 5 took the drums 6.6 dB down on fuzz) */
    }
}
/* THE SLIME WASHES THE SOUND (it muffled it until 2026-12-14: the site's masterFilt morph, 2026-11-21, gentler; Flah 2026-11-25: the slime's
 * modulation "not too much and accurate to the visual"). As the goo you see fills the tank (sh_goo_fill, the same
 * coverage the screen draws), the melody and the chords close a low-pass with no resonance, open at an empty tank,
 * ~3 kHz just under the burst (the site closes its whole mix to 1.4 kHz), and the melody's room send blooms a little:
 * plinky to harmonious. The bass and the drums keep the groove. The site's curve: (fill / 0.9) ^ 1.5, so a third-full
 * tank is barely touched; it follows the fill with the site's 0.6 s lag, so a burst opens it again as the goo drains.
 * Only while the slime is on (it is the slime's). A person's own FILTER wins where it is darker; a high-pass stays.
 * 2026-12-14, back with the LIQUID (sl_liq_level), as a WASH with no filter: the low-pass is a sample-rate job in the audio
 * interrupt (fm1-emu, a full tank at 200 bpm, 44 s: two filters 1383 frames, one 1436, none 1465; the worst 5 s window 30.9
 * fps with one against 32.7). Instead the melody's and the chords' room and the melody's echo bloom as it fills (sends: no
 * cost), and a note rings softer the fuller it is (SL_SOFTEN: the goo's "a goo-slathered hit rings softer and rounder"; the
 * melody's sounds are darker played softer). A person's own FILTER is theirs alone again. */
#define SL_BLOOM 16                         /* the melody's and the chords' reverb sends, more at a full tank (of 127) */
#define SL_ECHO 12                          /* the melody's echo send, more at a full tank (of 127) */
static uint8_t sl_bloom, sl_echo;
/* THE NOTES SWELL WITH THE LIQUID (Flah 2026-12-22: "the ADSR and reverb fx etc should adjust accordingly and do so
 * smoothly"): as it rises the melody's and the chords' notes come in softer and ring longer, and as it pours out of a
 * broken wall they tighten again, with the sends. Added over the sound's or the person's own envelope, a step at a time,
 * never read back as theirs (sl_env_own). An FM sound has its own envelopes (its sends bloom still). */
#define SL_SWELL_A 12                       /* attack, more at a full tank (of 127) */
#define SL_SWELL_R 18                       /* release */
static uint8_t sl_swell_a, sl_swell_r;      /* what the liquid asks for now */
static uint8_t sl_swell_on[3][2];           /* what is on each part's P_ATK and P_REL now */
static int32_t sl_env_own(uint32_t part, uint32_t id)   /* a part's envelope value without the liquid's share */
{
    int32_t v = trk[part % 3u].p[id];
    return id == P_ATK ? v - sl_swell_on[part % 3u][0] : id == P_REL ? v - sl_swell_on[part % 3u][1] : v;
}
static void sl_swell_put(uint32_t part)
{
    static const uint8_t ID[2] = {P_ATK, P_REL};
    uint32_t i;
    if (part != SL_P_MEL && part != SL_P_COMP) return;
    for (i = 0; i < 2u; i++) {
        int32_t own = sl_env_own(part, ID[i]), want = i ? sl_swell_r : sl_swell_a;
        if (own + want > 127) want = own > 127 ? 0 : 127 - own;
        trk[part].p[ID[i]] = (int16_t)(own + want); sl_swell_on[part][i] = (uint8_t)want;
    }
}
/* the slime's share on a synth part's reverb and echo sends, over the person's own (sl_fxs) */
static void sl_morph_put(uint32_t part)
{
    const sl_fx *f = &sl_fxs[part % SL_NPARTS];
    if (part != SL_P_MEL && part != SL_P_COMP) return;
    int r = f->space + sl_bloom, d = f->echo + (part == SL_P_MEL ? sl_echo : 0);
    trk[part].p[P_TFLT] = f->filt;
    trk[part].p[P_REV] = (int16_t)(r > 127 ? 127 : r);
    trk[part].p[P_DLY] = (int16_t)(d > 127 ? 127 : d);
}
/* SWING (the DRUMS page's knob 4, Flah 2026-11-25: "change the feel knob to a swing thing"; the drums felt "very rigid").
 * Measured first (the host bench, pop at 100 bpm, every hit's onset): the band's odd 16ths already landed 14 ms late at the
 * old 15% (the site's default drums: ~3 ms, its "Human" groove), so the swing was there, only faint. Now one swing, 0..50%
 * (50%: the odd 16th 37 ms late at 100 bpm, nearly a triplet), 22% by default; with the slime on and the knob not turned it
 * BREATHES 13..31% over ~62 s, the site's MODS swing (index.html MODS swingSl: c 22, d 9, rate 0.016). It moves the band's
 * 16ths and the tank's grid together (slime_block, tank.c tick_interval), so the balls and the drums agree. */
static double sl_swing = 0.22;              /* the person's swing (the knob) */
/* randomize DRUMS (amt 0..1) lets it wander round the knob's, up to +-6%, over ~62 s (it used to breathe 13..31% with the
 * slime on: the site's MODS swing) */
static void sl_swing_tick(float amt, uint32_t ms)
{
    double s = sl_swing + (double)amt * 0.06 * sin((double)(ms % 62500u) * 0.001 * 0.016 * 6.283185307);
    sl_swing_want = s < 0.0 ? 0.0 : s > 0.5 ? 0.5 : s;
}
/* once a conductor pass (or a host block): on = the slime on and playing, fill the goo's coverage, dt the ms since */
static float sl_liq_T, sl_liq_level;       /* the liquid: how full the shape's life makes it, how full the screen says it is (0..1) */
static void sl_slime_morph(int on, double fill, uint32_t dt)
{
    float f = on ? (float)(fill / 0.9) : 0.0f, w;
    f = f < 0.0f ? 0.0f : f > 1.0f ? 1.0f : f;
    sl_wash += (f - sl_wash) * ((float)dt / (600.0f + (float)dt));   /* the site's setTargetAtTime(.., 0.6) */
    w = sl_wash * sl_wash;                                         /* the site's wash: a square taper */
#ifndef SL_SAB_NOSWELL
    if ((uint8_t)(w * SL_SWELL_A + 0.5f) != sl_swell_a || (uint8_t)(w * SL_SWELL_R + 0.5f) != sl_swell_r) {
        sl_swell_a = (uint8_t)(w * SL_SWELL_A + 0.5f); sl_swell_r = (uint8_t)(w * SL_SWELL_R + 0.5f);
        sl_swell_put(SL_P_MEL); sl_swell_put(SL_P_COMP);
    }
#endif
    if ((uint8_t)(w * SL_BLOOM + 0.5f) != sl_bloom || (uint8_t)(w * SL_ECHO + 0.5f) != sl_echo) {
        sl_bloom = (uint8_t)(w * SL_BLOOM + 0.5f); sl_echo = (uint8_t)(w * SL_ECHO + 0.5f);
        sl_morph_put(SL_P_MEL); sl_morph_put(SL_P_COMP);
    }
}
/* a part's fx onto SLOOP's parameters */
static void sl_fx_apply(uint32_t part)
{
    const sl_fx *f = &sl_fxs[part % SL_NPARTS];
    track_t *t = part == SL_P_DRUMS ? TDRUM : &trk[part];
    t->p[P_TFLT] = f->filt;
    t->p[P_PAN] = f->pan;
    sl_insert_of(f->ctype, f->ctype ? f->camt : 0u, t->p);
    if (part == SL_P_DRUMS) {
        song.g[G_DUCK] = f->drive;                          /* PUNCH */
        song.g[G_DRDLY] = f->echo;
        song.g[G_DRREV] = f->space;
    } else {
        t->p[P_DIST] = f->drive; t->p[P_DLY] = f->echo; t->p[P_REV] = f->space;
        sl_morph_put(part);
    }
}
/* the part's fx as they stand on the track (the sound's own sends, after a sound loads with fx preset 0) */
static void sl_fx_read(uint32_t part)
{
    sl_fx *f = &sl_fxs[part % SL_NPARTS];
    const track_t *t = part == SL_P_DRUMS ? TDRUM : &trk[part];
    f->filt = (int8_t)t->p[P_TFLT]; f->ctype = 0; f->camt = 0; f->pan = (int8_t)t->p[P_PAN];
    if (part == SL_P_DRUMS) { f->drive = (uint8_t)song.g[G_DUCK]; f->echo = (uint8_t)song.g[G_DRDLY]; f->space = (uint8_t)song.g[G_DRREV]; }
    else { f->drive = (uint8_t)t->p[P_DIST]; f->echo = (uint8_t)t->p[P_DLY]; f->space = (uint8_t)t->p[P_REV]; }
}
static void sl_fx_preset(uint32_t part, uint32_t pi)
{
    pi %= SL_NFXP;
    sl_fxp[part % SL_NPARTS] = (uint8_t)pi;
    if (pi == 0u) {                                        /* the sound's own: reload the sound's sends */
        if (part == SL_P_DRUMS) { song.g[G_DUCK] = GP[G_DUCK].def; song.g[G_DRDLY] = GP[G_DRDLY].def; song.g[G_DRREV] = GP[G_DRREV].def; TDRUM->p[P_TFLT] = 0; TDRUM->p[P_ITYPE] = 0; }
        else { const sl_snd *s = sl_snd_entry(part, sl_snd_of[part]); int pi2 = sl_preset_named(s->eng, s->name); const preset_t *pr = &ENGINES[s->eng]->presets[pi2 < 0 ? 0 : pi2];
               static const uint8_t FX_DEF[4] = {0, 24, 28, 36}; track_t *t = &trk[part];
               for (uint32_t i = 0; i < 4u; i++) t->p[P_DIST + i] = (int16_t)(pr->fx[i] ? pr->fx[i] - 1 : FX_DEF[i]);
               t->p[P_TFLT] = 0; t->p[P_ITYPE] = 0; }
        sl_fx_read(part);
        sl_morph_put(part);                                /* (the slime's share on top of the sound's own) */
        return;
    }
    sl_fxs[part % SL_NPARTS] = SL_FXP[pi].fx;
    sl_fx_apply(part);
}
/* a synth part's sound: SLOOP's preset, its measured trim, then its fx again (a preset brings its own sends) */
static void sl_part_sound(uint32_t part, uint32_t i)
{
    const sl_snd *s = sl_snd_entry(part, i);
    sl_snd_of[part] = (uint8_t)(i % sl_snd_count(part));
    sl_sound_on(part, s->eng, s->name);
    trk[part].p[P_ED_FX] = (int16_t)(trk[part].p[P_ED_FX] + s->trim);
    if (part < 3u) { sl_swell_on[part][0] = sl_swell_on[part][1] = 0; sl_swell_put(part); }   /* (the preset's own envelope is on: the liquid's share over it) */
    if (sl_fxp[part] == 0u) { sl_fx_read(part); sl_morph_put(part); }
    else sl_fx_apply(part);
    slime_levels();                                        /* (SLOOP's preset loader put the level back to its default) */
}

/* every scale (fm1/core/music.c: the site's 28 and the FM-1's own), in the SONG page's order: the modes, the minors
 * and majors with a twist, the symmetric ones, the pentatonics and the blues, then the tunings between the keys (a
 * whole tuning: each key is its next step). On the SONG page's KNOB 4 */
#define SL_NSCALE 52u
static const char *const SL_SCALES[SL_NSCALE] = {"major", "minor", "dorian", "phrygian", "lydian", "mixolydian", "locrian", "harmMin", "melMin", "harmMaj", "hijaz", "bhairav", "hungarianMin", "lydianDom", "altered", "dorianSharp4", "lydianAug", "locrianNat2", "neapMin", "neapMaj", "persian", "enigmatic", "prometheus", "bebopDom", "wholeTone", "dimHW", "dimWH", "augmented", "pentaMaj", "pentaMin", "blues", "bluesMaj", "egyptian", "hirajoshi", "inSen", "iwato", "kumoi", "yo", "ryukyu", "chromatic", "maqamRast", "maqamBayati", "maqamSaba", "slendro", "pelog", "neutral7", "justMaj", "overtone", "edo19", "edo19all", "edo24", "edo31"};
static const char *const SL_SCALE_NAME[SL_NSCALE] = {"major", "minor", "dorian", "phrygian", "lydian", "mixolydian", "locrian", "harmonic minor", "melodic minor", "harmonic major", "phrygian dominant (hijaz)", "double harmonic (bhairav)", "hungarian minor", "lydian dominant", "altered (super locrian)", "dorian #4 (ukrainian)", "lydian augmented", "locrian natural 2", "neapolitan minor", "neapolitan major", "persian", "enigmatic", "prometheus", "bebop dominant", "whole tone", "diminished, half-whole", "diminished, whole-half", "augmented", "pentatonic", "minor pentatonic", "blues", "major blues", "egyptian (suspended)", "hirajoshi", "in sen", "iwato", "kumoi", "yo", "ryukyu", "chromatic", "maqam rast", "maqam bayati", "maqam saba", "slendro", "pelog", "7-edo (thai)", "just major", "overtone (harmonics 8-15)", "19-edo, 7 notes", "19-edo, all 19", "24-edo, all 24", "31-edo, all 31"};
static const char *const SL_SCALE_SHORT[SL_NSCALE] = {"major", "minor", "dorian", "phryg", "lydian", "mixo", "locrian", "harm m", "mel m", "harm M", "phr dom", "dbl hrm", "hung m", "lyd dom", "altered", "dor #4", "lyd aug", "loc n2", "neap m", "neap M", "persian", "enigma", "prometh", "bebop", "whole", "dim hw", "dim wh", "aug", "pent", "m pent", "blues", "M blues", "egypt", "hirajo", "in sen", "iwato", "kumoi", "yo", "ryukyu", "chrom", "rast", "bayati", "saba", "slendro", "pelog", "7 edo", "just", "overtn", "19 (7)", "19 edo", "24 edo", "31 edo"};
/* a key or a MIDI note, in the scale: a whole tuning (more than 12 notes) steps one note a key; any other scale takes
 * the note nearest the key (the site's snapToScale) */
static double sl_snap_cents(const sh_scale *sc, int midi, int root)
{
    double cents;
    if (sc->n > 12) cents = (double)sh_cents_for_degree(sc, midi - root);
    else {
        double want = ((double)midi - (double)root) * 100.0, oct = floor(want / 1200.0), in = want - oct * 1200.0, best = 0, bd = 1e9;
        int d;
        for (d = 0; d <= sc->n; d++) {
            double c = d == sc->n ? 1200.0 : (double)sc->cents[d], a = c > in ? c - in : in - c;
            if (a < bd) { bd = a; best = c; }
        }
        cents = oct * 1200.0 + best;
    }
    return cents;
}
/* NOTES (the ENV page): a part's own envelope over its sound's (attack, decay, sustain, release, glide); 0: the sound's */
static uint8_t sl_env_on[3], sl_env_v[3][5];
/* An FM sound's envelope is its carriers' (SLOOP's FM6 ignores the track's ADSR), so on an FM sound the same four knobs
 * reshape the carriers from the patch's own (Flah 2026-11-25: the chords' ENV page "just says FM for them all? useless
 * ... make them same as the other 2"): 64 (50%) is the sound as made; attack slows R1, decay slows R2 and R3, sustain
 * lifts or lowers L3 (99 full, 0 none), release slows R4. The patch is re-read from its slot each time (no drift), in
 * the main loop, and again whenever FM6 reloads it (a new sound, fm6_poll): sl_fm_env_poll */
static uint8_t sl_fm_env_gen[3] = {0xFF, 0xFF, 0xFF};   /* fm6_pgen when our shape went on (0xFF: put it on again) */
static int sl_env_is_fm(uint32_t part) { return sl_snd_entry(part, sl_snd_of[part % 3u])->eng == 9u; }
static void sl_fm_env_apply(uint32_t part)
{
    uint8_t *v = fm6_patch[part % 3u];
    uint32_t car, k;
    const uint8_t *e = sl_env_v[part % 3u];
    fm6_load_slot(part % 3u, (uint32_t)trk[part % 3u].p[P_E7]);
    car = fm6_carriers(v[FP_ALG]);
    for (k = 0; k < 6u; k++) if ((car >> k) & 1u) {
        uint8_t *o = v + k * FP_OP;
        int a = e[0] - 64, d = e[1] - 64, s = e[2] - 64, r = e[3] - 64, l3 = o[FP_L1 + 2];
        o[FP_R1] = (uint8_t)clamp((int32_t)o[FP_R1] - a * 3 / 4, 0, 99);
        o[FP_R1 + 1] = (uint8_t)clamp((int32_t)o[FP_R1 + 1] - d * 3 / 5, 0, 99);
        o[FP_R1 + 2] = (uint8_t)clamp((int32_t)o[FP_R1 + 2] - d * 3 / 5, 0, 99);
        o[FP_L1 + 2] = (uint8_t)clamp(s >= 0 ? l3 + (99 - l3) * s / 63 : l3 * (64 + s) / 64, 0, 99);
        o[FP_R1 + 3] = (uint8_t)clamp((int32_t)o[FP_R1 + 3] - r * 3 / 5, 0, 99);
    }
    fm6_pgen[part % 3u]++;
    sl_fm_env_gen[part % 3u] = fm6_pgen[part % 3u];
}
static void sl_fm_env_poll(void)             /* (the main loop) */
{
    uint32_t p;
    for (p = 0; p < 3u; p++)
        if (sl_env_on[p] && sl_env_is_fm(p) && !sl_busy(p) && sl_fm_env_gen[p] != fm6_pgen[p]) sl_fm_env_apply(p);
}
static void sl_env_put(uint32_t part)
{
    static const uint8_t P[5] = {P_ATK, P_DEC, P_SUS, P_REL, P_GLIDE};
    uint32_t i;
    if (sl_env_is_fm(part)) { sl_fm_env_gen[part % 3u] = 0xFF; trk[part % 3u].p[P_GLIDE] = sl_env_v[part % 3u][4]; return; }   /* (the main loop puts it on) */
    for (i = 0; i < 5u; i++) trk[part % 3u].p[P[i]] = sl_env_v[part % 3u][i];
    sl_swell_on[part % 3u][0] = sl_swell_on[part % 3u][1] = 0; sl_swell_put(part % 3u);
}
/* THE ARP ON THE MELODY (Flah 2026-12-01: "change ARP mode to no longer affect the chords, but to affect the melody
 * itself ... press and hold notes u want to arp, and then hit the far-right F# note on the keybed to allow u to do a
 * HOLD ... if u havent input notes after 4 bars ... allow the ARP to keep rolling but to intelligently select notes that
 * work harmonically in tune with the current chord and bassline ... adding a 2nd or 9th of the chord ... to help lead
 * into the next chord"). ARP on: the keys you hold are arpeggiated on the melody's sound (pattern, rate, octaves, gate as
 * the page sets); the top F# toggles HOLD (the notes keep going after you let go; a new chord, pressed after letting go,
 * replaces them; its own note never plays). No key for 4 bars and nothing held: the arp plays on by itself from the
 * band's chord: chord tones on the beats, now and then the chord's 9th (a whole step over its root, where the scale has
 * it) or a passing note on the steps between, and the last note before the chord changes a step or less from one of the
 * next chord's notes. The band's chords play as written. */
#define SL_ARP_HOLDKEY 25u
#ifdef SL_DEVICE
static volatile int8_t sl_octave;           /* (declared again below with the device's panel state: a C tentative definition) */
#define SL_ARP_OCT sl_octave                        /* (the keyboard's octave; the host bench: 0) */
#else
#define SL_ARP_OCT 0
#endif                          /* the top F# (key 25: F3 + 25 = F#5) */
static uint8_t sl_arp_latch;                        /* HOLD on */
static uint32_t sl_arp_latched, sl_arp_held, sl_arp_was_held;   /* key masks: latched, held now, held at the last look */
static uint32_t sl_arp_hand_bar = 0xFFFFFFFFu;      /* the bar the hand last held a note for the arp */
static double sl_arp_last = -1.0e9;                 /* the arp's last note (cents), for the leading note */
static void sl_arp_hold_key(void)                  /* the top F#: HOLD on (what is held now is kept) or off */
{
    sl_arp_latch = (uint8_t)!sl_arp_latch;
    sl_arp_latched = sl_arp_latch ? (sl_arp_held & ~(1u << SL_ARP_HOLDKEY)) : 0u;
}
static uint32_t sl_arp_keys_now(void)               /* the keys the arp plays now (HOLD's or held) */
{
    return sl_arp_latch ? sl_arp_latched : sl_arp_held;
}
static void sl_arp_keys_tick(uint32_t held)         /* the conductor: the keys held now (the HOLD key never counts) */
{
    held &= ~(1u << SL_ARP_HOLDKEY);
    if (held) {
        sl_arp_hand_bar = sl_stat.bars;
        if (sl_arp_latch) sl_arp_latched = sl_arp_was_held ? (sl_arp_latched | held) : held;   /* a new chord replaces the old */
    }
    sl_arp_held = held; sl_arp_was_held = held;
}
static uint32_t sl_scale_mask(void)                 /* the scale's pitch classes over the key (rounded to the semitone) */
{
    const sh_scale *sc = sl_tank.s.scale;
    uint32_t m = 0; int i;
    for (i = 0; sc && i < sc->n; i++) { int r = (int)(sc->cents[i] / 100.0f + (sc->cents[i] < 0 ? -0.5f : 0.5f)); m |= 1u << (uint32_t)(((r % 12) + 12) % 12); }
    return m ? m : 0xFFFu;
}
static uint32_t sl_chord_mask(int next, int *root)  /* the band's chord (this one, or the next) as pitch classes over the key */
{
    const sh_scale *sc = sl_tank.s.scale;
    uint32_t m = 0; int k, r;
    int ci = next ? sl_band.cm_next : sl_band.cm_cur;
    if (sl_band.cm_n > 0 && ci >= 0) {
        r = ((sl_band.cm_root[ci] % 12) + 12) % 12;
        for (k = 0; k < 5 && SH_CQ_IV[sl_band.cm_qual[ci] % SH_NCQ][k] != 255; k++) m |= 1u << (uint32_t)((r + SH_CQ_IV[sl_band.cm_qual[ci] % SH_NCQ][k]) % 12);
    } else {
        int d = next ? sl_bar.next : sl_bar.chord;
        r = (int)(sh_cents_for_degree(sc, d) / 100.0f + 0.5f);
        r = ((r % 12) + 12) % 12;
        for (k = 0; k < 7; k += 2) {                    /* root, third, fifth, seventh, from the scale */
            int c = (int)(sh_cents_for_degree(sc, d + k) / 100.0f + 0.5f);
            if (k < 6 || sl_band.npadv > 3) m |= 1u << (uint32_t)(((c % 12) + 12) % 12);
        }
    }
    if (root) *root = r;
    return m;
}
static int sl_arp_list(double *t, uint32_t keys)    /* the held keys as cents over the key, low to high, over the octaves */
{
    const sh_scale *sc = sl_tank.s.scale;
    double v[27]; int n = 0, i, j, k = 0;
    for (i = 0; i < 27; i++) if ((keys >> i) & 1u) v[n++] = sl_snap_cents(sc, 53 + i + 12 * SL_ARP_OCT, sl_root);
    for (i = 1; i < n; i++) for (j = i; j > 0 && v[j] < v[j - 1]; j--) { double x = v[j]; v[j] = v[j - 1]; v[j - 1] = x; }
    for (j = 0; j < (int)sl_arp_oct; j++) for (i = 0; i < n && k < 40; i++) t[k++] = v[i] + 1200.0 * j;
    return k;
}
static int sl_arp_auto_list(double *t)              /* by itself: the chord's notes from the root up, over the octaves */
{
    int root, k = 0, j, pc; uint32_t m = sl_chord_mask(0, &root);
    for (j = 0; j < (int)sl_arp_oct; j++)
        for (pc = 0; pc < 12; pc++) { int p = (root + pc) % 12; if ((m >> p) & 1u) t[k++] = (double)(((p - root + 12) % 12) + root) * 100.0 + 1200.0 * j; }
    return k;
}
static void sl_arp_step(uint32_t s, double step_ms)
{
    double t[40];
    uint32_t keys = sl_arp_keys_now(), per = SL_ARP_RATE[sl_arp_rate % SL_ARP_NRATE].per_beat, q;
    int idle = !keys && (sl_arp_hand_bar == 0xFFFFFFFFu || sl_stat.bars - sl_arp_hand_bar >= 4u);
#ifdef SL_SAB_ARPCHORD
    int n = sl_arp_auto_list(t);                     /* (sabotage: the old arp, the chord's notes whatever is held) */
#else
    int n = keys ? sl_arp_list(t, keys) : idle ? sl_arp_auto_list(t) : 0;
#endif
    if (n <= 0) return;
    for (q = (s * per + 3u) / 4u; q * 4u < (s + 1u) * per; q++) {
        double at = (double)q * 4.0 / (double)per - (double)s, slot = 4.0 / (double)per * step_ms, c;
        uint32_t len = 2u * (uint32_t)(n > 1 ? n - 1 : 1), i = sl_arp_i++, k;
        int vel, strong = q % per == 0u, kind = 0;   /* kind (the log): 0 a chord / held note, 1 a 9th, 2 a passing note, 3 leading */
        switch (sl_arp_pat % SL_ARP_NPAT) {
        case SL_ARP_UP: k = i % (uint32_t)n; break;
        case SL_ARP_DOWN: k = (uint32_t)n - 1u - i % (uint32_t)n; break;
        case SL_ARP_UPDOWN: k = i % len; if (k >= (uint32_t)n) k = len - k; break;
        default: sl_arp_seed = sl_arp_seed * 1664525u + 1013904223u; k = (sl_arp_seed >> 16) % (uint32_t)n; break;
        }
        c = t[k];
#ifdef SL_SAB_ARPDUMB
        if (0) {                                     /* (sabotage: no thought behind the notes) */
#else
        if (idle) {   /* the thought behind each note */
#endif
            int root; uint32_t sm = sl_scale_mask(), cm = sl_chord_mask(0, &root);
            int last_slot = q == 4u * per - 1u;          /* the bar's last arp note */
            int change = sl_band.cm_n > 0 ? (sl_band.cm_left <= 1 && sl_band.cm_next != sl_band.cm_cur) : (sl_bar.next != sl_bar.chord);
            uint32_t r8 = (sl_arp_seed >> 8) & 255u;
            sl_arp_seed = sl_arp_seed * 1664525u + 1013904223u;
            if (last_slot && change) {                     /* lead into the next chord: its note nearest the last one, a step away */
                uint32_t nm = sl_chord_mask(1, 0); double best = c, bd = 1e9; int st;
                for (st = -14; st <= 14; st++) { double cand = sl_arp_last + st * 100.0; int pc = (((int)(cand / 100.0 + (cand < 0 ? -0.5 : 0.5))) % 12 + 12) % 12;
                    if (!((sm >> pc) & 1u)) continue;
                    {   int d, near = 99;   /* how close it is to a next-chord note */
                        for (d = -2; d <= 2; d++) if ((nm >> (uint32_t)(((pc + d) % 12 + 12) % 12)) & 1u) { int a = d < 0 ? -d : d; if (a < near) near = a; }
                        if (near <= 2 && (st < 0 ? -st : st) + near * 2 < bd) { bd = (st < 0 ? -st : st) + near * 2; best = cand; } } }
                c = best; kind = 3;
            } else if (!strong && r8 < 90u) {              /* a weak step: the 9th, or a passing note toward the next chord note */
                int nine = (root + 2) % 12;
                if (r8 < 45u && ((sm >> (uint32_t)nine) & 1u)) { double base = c - (double)((((int)(c / 100.0 + 0.5)) % 12 - root + 12) % 12) * 100.0; c = base + 1400.0; kind = 1; }
                else if (sl_arp_last > -1.0e8) {
                    double mid = (sl_arp_last + c) * 0.5; int pc = (((int)(mid / 100.0 + 0.5)) % 12 + 12) % 12;
                    if ((sm >> pc) & 1u && !((cm >> pc) & 1u)) { c = (double)((int)(mid / 100.0 + 0.5)) * 100.0; kind = 2; }
                }
            }
        }
        vel = strong ? 84 : 70;                            /* (the slot on a beat a little stronger) */
        vel += (int)((sl_arp_seed >> 24) & 7u) - 3; sl_arp_seed = sl_arp_seed * 1664525u + 1013904223u;
        SL_LOG("AR %u %u %u %d %d %.0f\n", sl_band.bar, s, q, strong, kind, c);
        sl_play_at(SL_TRK_MEL, sl_root, c, vel, sl_at(at * step_ms), sl_ms_to_block(slot * (double)sl_arp_gate / 100.0));
        sl_arp_last = c;
    }
}
#ifndef SL_DEVICE
static void slime_hook(uint32_t n) { (void)n; }   /* the host bench schedules and plays its own blocks (slimehost.c) */
#endif
#ifdef SL_DEVICE
/* ------------------------------------------------------------------ the device ---
 * SLOOP's mixer calls slime_hook before each block it mixes (patch_sloop.py), in the audio interrupt. The main loop
 * (slime_ui.c) owns the tank, the band, the fx and the mix (the conductor); sound changes go through the interrupt,
 * where SLOOP's preset fade expects them. */
static volatile uint32_t sl_key_req;        /* note keys pressed (bit k = key k, F3 up) */
static volatile uint8_t sl_run;             /* PLAY: everything moves. Off at power-on: nothing plays until PLAY, so a person
                                             * can set it up first (Flah 2026-11-18); keys still play their notes */
static volatile uint8_t sl_reform_req;      /* a new shape (at the next downbeat) */
static volatile uint8_t sl_space_req;       /* portals switched by hand: the same tank goes on, its holes open or shut (Flah
                                             * 2026-12-14: "toggled on/off simply without making the shit reset entirely") */
static volatile uint8_t sl_shape_req;       /* a shape picked by hand: the same tank goes on, its walls gliding into the new shape
                                             * (Flah 2026-12-14: "change shapes on fly too without it resetting note data, it
                                             * should flow smoothly and not jittery"; tank.c sh_tank_reshape) */
static volatile uint32_t sl_tdbg[14];       /* (toggle-check.sh / shape-check.sh / liquid-check.sh: the notes in the tank, the shapes so
                                             * far, portals, how open x100, its walls, the glide x100, the liquid x1000, the wash
                                             * x1000, frames it poured out of an open wall, the most it held x1000, notes played) */
#ifndef SL_SAB_SHAPERESET
#define SL_SAB_SHAPERESET 0                 /* (a sabotage build, 1: the shape knob starts a new shape again: shape-check fails) */
#endif
#ifndef SL_SAB_NOWASH
#define SL_SAB_NOWASH 0                     /* (a sabotage build, 1: the liquid does not reach the sound: liquid-check fails) */
#endif
/* THE LIQUID (Flah 2026-12-14: "fill up the geometry gradually with a more simplified way to resemble it filling up with
 * slime/liquid that isnt going to cause additional lag, so we can still incorporate the built in auto slow/reverb wash
 * thing that gradually fills until the geometries break, or how it could spill out or empty from broken walls"). The 800
 * drops that lagged (gone 2026-12-01) come back as one number: the conductor says how full the shape's life has made it
 * (sl_liq_T: SONG x2's bars, brimming at the burst; "the shape stays": to three quarters and held), the screen (slime_ui.c)
 * pours it in toward that, lets it out through an open wall, and says how full it is (sl_liq_level). That level washes
 * the melody and the chords (their room and echo bloom, the notes soften: sl_slime_morph) and settles the notes (tank.c s.liq). */
#ifndef SL_SAB_SPACERESET
#define SL_SAB_SPACERESET 0                 /* (a sabotage build, 1: the portals knob starts a new shape again: toggle-check fails) */
#endif
static volatile uint8_t sl_snd_req[3] = {0xFF, 0xFF, 0xFF};   /* a part's new sound (an index into its list) */
static volatile uint8_t sl_kit_req = 0xFF, sl_scale_req = 0xFF;
static volatile int8_t sl_root_req;         /* the key moved by hand: semitones */
static volatile int8_t sl_octave;           /* OCT- / OCT+: the keyboard's octave, -2..2 */
static volatile uint8_t sl_walls = 6, sl_space, sl_kit, sl_scale;   /* (sl_slime went 2026-12-01: LFO is randomize now) */
/* THE SHAPES, by name (Flah 2026-11-25: "change that to the actual shape names instead of walls ... tirangle square
 * octahedron etc"): the regular polygons and the SHARDS (tank.c s.shard: a polygon with every side its own length). The
 * solids (cube, octahedron ...) and the curved shapes come next; see _docs/specs/2026-11-25-fm1-play-pass */
typedef struct { uint8_t walls, shard; const char *name; } sl_shape_t;
#define SL_NSHAPE 14u
static const sl_shape_t SL_SHAPE[SL_NSHAPE] = {
    {3, 0, "triangle"}, {4, 0, "square"}, {5, 0, "pentagon"}, {6, 0, "hexagon"}, {7, 0, "heptagon"}, {8, 0, "octagon"},
    {9, 0, "nonagon"}, {10, 0, "decagon"}, {12, 0, "dodecagon"},
    {4, 1, "shard 4"}, {5, 2, "shard 5"}, {6, 3, "shard 6"}, {7, 4, "shard 7"}, {8, 5, "shard 8"},
};
static volatile uint8_t sl_shape = 3u;      /* an index into SL_SHAPE (hexagon); sl_walls follows it */
#ifdef SL_WILD                               /* BEND, HOME's fourth set of knobs: the shape a hand made (tank.c corner_base) */
static uint8_t sw_bent, sw_nc = 6u, sw_k[3] = {16u, 16u, 16u};   /* its corners; squash, point, lean: 1..31, 16 the middle */
static uint32_t sw_code(void) { return 0x80000000u | sw_k[0] | (uint32_t)sw_k[1] << 5 | (uint32_t)sw_k[2] << 10; }
static void sl_shape_set(uint32_t i) { sw_bent = 0; sl_shape = (uint8_t)(i % SL_NSHAPE); sl_walls = SL_SHAPE[sl_shape].walls; }
#define SW_SHARD(e) (sw_bent ? sw_code() : (e))
#else
#define SW_SHARD(e) (e)
static void sl_shape_set(uint32_t i) { sl_shape = (uint8_t)(i % SL_NSHAPE); sl_walls = SL_SHAPE[sl_shape].walls; }
#endif
/* AUTO NOTES (HOME knob 4; Flah 2026-12-01, taking back 11-25's "you don't need auto note": "make knob 4 turn on and off
 * auto note drops, if u start playing disengage it for 4 bars, if no activity allow the auto slime player to take over").
 * On, the tank's auto player (the site's melody, melody.c, in the key) drops notes; a key or a MIDI note takes over at
 * once (its auto balls melt) and the auto player waits until 4 whole bars have gone by with no hand */
static uint8_t sl_auto_on;
static volatile uint32_t sl_hand_bar = 0xFFFFFFFFu;   /* the bar of the last note a hand played (none yet) */
static volatile uint8_t sl_melt_req;                  /* the auto balls to melt (the conductor does it: the tank is its) */
static uint32_t sl_auto_melted;                       /* (checks: auto balls melted by a hand) */
static volatile uint32_t sl_adbg[4];                  /* (auto-emu.sh: auto balls now, the most seen, melted by a hand, live) */
static uint32_t sl_auto_live(void);
#define sl_auto sl_auto_live()
static volatile uint8_t sl_pinned = 1;      /* the key held where SONG sets it (2026-12-01: the default; SONG x2 "key: moves" lets
                                             * the key journey walk it a fifth at a time) */
static volatile int8_t sl_spin;
/* the TANK page: the melody's notes a bar (the site's auto adjuster aims at 8: SL_BUSY / 8 scales the aim) and how many
 * bars a shape lives before the slime bursts it into a new one (0: it stays) */
static const uint8_t SL_BUSY[5] = {4, 6, 8, 12, 16};
static const uint8_t SL_CYCLE[4] = {32, 64, 128, 0};
static uint8_t sl_dens = 2, sl_cycle = 1;
static uint8_t sl_hand_shape;               /* the walls or the portals turned by hand: the slime's reforms keep them (the site:
                                             * "a shape or space picked by hand stays") */
static volatile uint32_t sl_lit_until[27];  /* key LEDs: fm1_ms until which key k glows (the melody rang its note) */
static volatile uint32_t sl_beat_ms;        /* the band's last downbeat */
static uint8_t sl_started, sl_was_run = 1;
static uint32_t sl_bars_shape, sl_seed = 7, sl_shard_now;   /* sl_shard_now: the shard the tank is (or is gliding into) */
static volatile uint32_t sl_reforms;

static uint32_t sl_reform_us_max;
static void sl_on_reform(void);          /* slime_ui.c: the burst */
static void sl_start_shape(void)
{
#ifdef SL_DEVICE
    uint32_t t0 = fm1_ticks();
#endif
    sh_tank_settings s = sh_tank_defaults();
    s.walls = sl_walls; s.space = sl_space ? SH_SPACE_PORTAL : SH_SPACE_NORMAL; s.spin = (double)sl_spin;
    s.shard = SW_SHARD(SL_SHAPE[sl_shape % SL_NSHAPE].shard ? SL_SHAPE[sl_shape % SL_NSHAPE].shard * 7919u + sl_seed : 0u);   /* (a new shard each time) */
    sl_shard_now = s.shard;
    s.scale = sh_scale_by_id(SL_SCALES[sl_scale % SL_NSCALE]);
    s.auto_notes = sl_auto;
    s.guard = 1;                                           /* no note stuck ringing a wall (stucktest.c), the web's room */
    s.worm_pop = 1;                                        /* bigger holes, popping open on random walls, out on the grid */
    s.worm_hold = 16;                                      /* (pop: each hole lives half of it, 8 beats: 2 bars; 2026-11-20 it was 4 beats, "they
                                                            * dont stay long enough before moving": Flah; 2026-11-25 "way too often") */
    s.worm_max = 2;                                        /* two open at once, not four (2026-11-25) */
    s.wall_hp = (int)(48.0f * (1.0f - 0.5f * sl_ramt(SL_R_SHAPES)));   /* (randomize SHAPES: to half, walls break sooner) */
                                         /* WALL HP: a wall breaks on its own notes, opens 2 bars (tank.c; walltest.c) */
    sl_on_reform();
    slime_start(s, sl_seed++, sl_root);
    sl_bars_shape = 0;
    sl_reforms++;
#ifdef SL_DEVICE
    { uint32_t us = (fm1_ticks() - t0) / FM1_TICKS_PER_US; if (us > sl_reform_us_max) sl_reform_us_max = us; }
#endif
}
/* a key, in the audio interrupt: its own note now (a hand is never quantized), in the tank's scale; the ball it throws
 * is the conductor's to add (the tank belongs to the main loop) */
static volatile uint8_t sl_ball_req;
/* a hand's note, in the audio interrupt: a key on the panel, or a note over MIDI (as the site's playNote). In a scale of
 * 12 notes or fewer, the key's own pitch snapped into the scale (the nearest degree); in a whole tuning (19, 31 notes)
 * each key is the next step of the tuning, so every microtone is under a finger (the key above the root's is degree 1) */

/* LEARN (HOME's third set of knobs, ADR 0018): the site's ear lessons with the keys as the answers. It plays, you answer, a
 * miss plays it again and lights the right key, and pressing that one goes on (not counted). The lesson has its own scale
 * (any of the 52, every tuning between the keys too): the band's stays as it was. Runs in the conductor (the interrupt); the
 * screen only reads it (slime_ui.c sl_lrn_line, the key lights). */
enum { LRN_FIND, LRN_COPY, LRN_CLIMB, LRN_BETWEEN, LRN_N };
enum { LQ_WAIT, LQ_PLAY, LQ_ANSWER, LQ_SHOW };             /* wait for PLAY; it plays; your turn; the right key is lit */
#ifndef SL_SAB_NOTEACH
#define SL_SAB_NOTEACH 0                                   /* (sabotage builds, learn-check.sh: a miss goes on; every key is right) */
#endif
#ifndef SL_SAB_ANYKEY
#define SL_SAB_ANYKEY 0
#endif
static volatile uint8_t sl_lrn;                            /* 1: the lesson has the keys and PLAY */
static volatile uint8_t sl_lq, sl_lgo;                     /* where the question is; the main loop asks: 1 a new one, 2 listen */
static uint8_t sl_lwhich, sl_lnames, sl_lnotes = 3, sl_lscale = 0xFF;   /* the four knobs (0xFF: the major pentatonic) */
static uint8_t sl_lgot, sl_lat, sl_lan, sl_ldn, sl_ldi, sl_lmiss;       /* right so far; the answer: where, how long; the demo; a miss in it */
static int16_t sl_ldemo[12], sl_lans[6];                   /* cents above the key */
static uint32_t sl_ldue, sl_lright, sl_lseed;
static const sh_scale *sl_lsc(void)
{
    if (sl_lscale >= SL_NSCALE) { uint32_t i; for (i = 0; i < SL_NSCALE; i++) if (!strcmp(SL_SCALES[i], "pentaMaj")) sl_lscale = (uint8_t)i; }
    return sh_scale_by_id(SL_SCALES[sl_lscale % SL_NSCALE]);
}
static int sl_ldeg(int d) { const sh_scale *s = sl_lsc(); return (int)(s->cents[d % s->n] + 0.5f) + 1200 * (d / s->n); }
static int sl_lpc(int midi) { int c = (int)sl_snap_cents(sl_lsc(), midi, sl_root); return ((c % 1200) + 1200) % 1200; }
static int sl_lhas(int d)                                  /* a key says this note now? (a whole tuning runs off the top of 27 keys) */
{
    int k, q, c = sl_ldeg(d) % 1200;
    for (k = 0; k < 27; k++) { q = sl_lpc(53 + k + 12 * sl_octave) - c; if (q >= -1 && q <= 1) return 1; }
    return 0;
}
static uint32_t sl_lrand(uint32_t n) { sl_lseed = sl_lseed * 1664525u + 1013904223u + (fm1_ticks() & 1023u); return (sl_lseed >> 16) % n; }
static int sl_lpick(int k) { int d = 0, t; for (t = 0; t < 24; t++) if (sl_lhas(d = (int)sl_lrand((uint32_t)k))) return d; return 0; }
static void sl_lrn_new(void)
{
    static const uint8_t PAT[4][3] = {{0, 1, 9}, {0, 1, 0}, {0, 1, 2}, {0, 2, 9}};   /* the site's (learn2.js PATTERNS); 9: none */
    static int last = -1;
    int nn = sl_lsc()->n, k = clamp(sl_lnotes, 2, nn > 12 ? 12 : nn), i, j, d;
    sl_lan = sl_ldn = sl_lat = sl_lmiss = 0;
    if (sl_lwhich == LRN_FIND) {                           /* the home note, then the one to find */
        for (j = 0; j < 8; j++) if ((d = sl_lpick(k)) != last) break;
        last = d;
        sl_ldemo[0] = 0; sl_ldemo[1] = sl_lans[0] = (int16_t)sl_ldeg(d); sl_ldn = 2; sl_lan = 1;
    } else if (sl_lwhich == LRN_COPY) {                    /* 2, 3, then 4 notes */
        sl_lan = sl_ldn = (uint8_t)(2 + sl_lgot / 2);
        for (i = 0; i < sl_ldn; i++) sl_ldemo[i] = sl_lans[i] = (int16_t)sl_ldeg(sl_lpick(k));
    } else if (sl_lwhich == LRN_CLIMB) {                   /* a shape twice, a step apart; the third is yours */
        const uint8_t *p = PAT[sl_lrand(4)];
        for (j = 0; j < 3; j++) for (i = 0; i < 3 && p[i] != 9u; i++) { int16_t c = (int16_t)sl_ldeg(p[i] + j); if (j < 2) sl_ldemo[sl_ldn++] = c; else sl_lans[sl_lan++] = c; }
    } else {                                               /* do re MI re do: mi on a key, or halfway between two */
        static const int16_t M[4] = {300, 350, 400, 350};
        int16_t m = M[sl_lrand(4)];
        sl_ldemo[0] = sl_ldemo[4] = 0; sl_ldemo[1] = sl_ldemo[3] = 200; sl_ldemo[2] = m; sl_ldn = 5; sl_lans[0] = m; sl_lan = 1;
    }
    sl_lq = LQ_WAIT;
}
static int sl_lrn_hits(int midi)                           /* does this key say the next note of the answer? (any octave) */
{
    int c, d;
    if (sl_lwhich == LRN_BETWEEN) {                        /* a black key: between; a white one: on a key */
        int black = (0x54A >> (((midi % 12) + 12) % 12)) & 1;
        return black == (sl_lans[0] == 350);
    }
    c = sl_lpc(midi) - sl_lans[sl_lat];
    d = ((c % 1200) + 1200) % 1200;
    return d <= 1 || d >= 1199;
}
static void sl_lrn_key(int midi, int vel)
{
    if (sl_lwhich != LRN_BETWEEN) sl_play_now(SL_TRK_MEL, sl_root, sl_snap_cents(sl_lsc(), midi, sl_root), vel, 151u);   /* (never the loop, the chords or the tank) */
    if (midi >= 53 && midi < 80) sl_lit_until[midi - 53] = fm1_ms + 140u;
    if (sl_lq != LQ_ANSWER && sl_lq != LQ_SHOW) return;    /* listen first */
    if (sl_lrn_hits(midi) || SL_SAB_ANYKEY) {
        if (++sl_lat < sl_lan) return;
        if (!sl_lmiss) { sl_lright++; if (++sl_lgot >= 5u) { sl_lgot = 0; if (sl_lnotes < 12u) sl_lnotes++; } }   /* five: one more note joins */
        sl_lgo = 1;
    } else if (sl_lq == LQ_ANSWER) {
        sl_lmiss = 1; sl_lat = 0;
        if (SL_SAB_NOTEACH) { sl_lgo = 1; return; }
        sl_ldi = 0; sl_ldue = fm1_ms + 700u; sl_lq = LQ_PLAY;   /* again, then the right key lights */
        if (sl_lwhich == LRN_CLIMB) { uint32_t i; for (i = 0; i < sl_lan && sl_ldn < 9u; i++) sl_ldemo[sl_ldn++] = sl_lans[i]; }   /* (with the third this time) */
    }
}
static void sl_lrn_tick(void)
{
    if (!sl_lrn) return;
    if (sl_lgo == 1) { sl_lgo = 0; sl_lrn_new(); }
    if (sl_lgo == 2) { sl_lgo = 0; if (sl_lq != LQ_PLAY) { sl_lat = 0; sl_ldi = 0; sl_ldue = fm1_ms; sl_lq = LQ_PLAY; } }
    if (sl_lq == LQ_PLAY && (int32_t)(fm1_ms - sl_ldue) >= 0) {
        if (sl_ldi < sl_ldn) { sl_play_now(SL_TRK_MEL, sl_root, sl_ldemo[sl_ldi++], 96, 130u); sl_ldue = fm1_ms + (sl_lwhich == LRN_FIND ? 650u : 430u); }
        else sl_lq = sl_lmiss ? LQ_SHOW : LQ_ANSWER;
    }
}

static void sl_note_in(int midi, int vel)
{
    if (sl_lrn) { sl_lrn_key(midi, vel); return; }
    sl_hand(sl_snap_cents(sh_scale_by_id(SL_SCALES[sl_scale % SL_NSCALE]), midi, sl_root), vel);
    if (sl_run) sl_ball_req++;                             /* (stopped, the tank stands still: a key only plays its note; a ball
                                                            * there sat frozen until PLAY) */
    if (midi >= 53 && midi < 80) sl_lit_until[midi - 53] = fm1_ms + 140u;
    if (sl_auto_live()) sl_melt_req = 1;                   /* the hand takes over from the auto player: its notes melt away */
    sl_hand_bar = sl_stat.bars;
}
static void sl_key(uint32_t k)
{
    if (sl_arp_on && !sl_lrn) {                            /* ARP: the keys feed the arp (the conductor reads them held); the top
                                                            * F# is HOLD */
        if (k == 25u) sl_arp_hold_key();
        return;
    }
    sl_note_in(53 + (int)k + 12 * sl_octave, 100);
}
#ifndef SL_SAB_NOWAIT
#define SL_SAB_NOWAIT 0                              /* (a sabotage build, 1: no 4-bar wait; autonotes-check.sh 2 must fail) */
#endif
static uint32_t sl_auto_live(void) { return sl_auto_on && !sl_arp_on && (   /* (the arp on: it is the melody, alone or by hand) */ SL_SAB_NOWAIT || sl_hand_bar == 0xFFFFFFFFu || sl_stat.bars - sl_hand_bar >= 4u) ? 1u : 0u; }

/* MIDI IN (the jack and USB, every channel): before SLOOP's own reading of it (fx.c calls slime_hook first), so a note
 * is a hand's as the site's midiMsg makes it: in the scale, a ball into the tank, into the loop while it records, and
 * steering the chords. Channel 10 plays the drum kit (GM notes: a pad controller). CC 1 and 74: the melody's filter
 * (down is darker); CC 7: the melody's level; CC 73 / 75 / 72: its attack, decay, release; CC 120 / 123: everything
 * stops sounding (the site: a controller's panic stops US too). The clock (0xF8) sets the tempo (its last two beats);
 * START plays from the top, CONTINUE plays, STOP stops. */
static volatile uint8_t sl_ext_top, sl_panic_req; /* for the main loop: play from the top; clear the tank */
static volatile uint32_t sl_ext_at;          /* the last clock tick in (sl_clock | 1; 0 never) */
static uint32_t sl_ck_t0, sl_ck_n;
static int sl_ext_clock(void) { return sl_ext_at && (sl_clock - sl_ext_at) < 1400u; }   /* a clock came in the last second */
static uint32_t sl_clk_at;                  /* MIDI OUT's clock: when it starts (the first beat sounds), its phase */
static uint8_t sl_clk_go;                    /* 0 stopped, 1 waiting to START, 2 running */
static float sl_clk_ph;
static volatile uint32_t sl_mclk_n;          /* realtime messages sent (fm1-emu's tests) */
static void sl_mo_rt(uint32_t st) { if (!sl_mclk_out) return; midi_out_event(0x0Fu | st << 8); sl_mclk_n++; }
static void sl_midi_cc(uint32_t cc, uint32_t v)
{
#ifdef SL_WILD
    if (cc == 64u) { sw_pedal_set(v >= 64u); return; }
    if (cc == 120u || cc == 123u) { sw_pedal = 0; trk[SL_TRK_MEL].bend = 0; sw_bend = 0; }
#endif
    if (cc == 1u || cc == 74u) { sl_fxs[SL_P_MEL].filt = (int8_t)(((int32_t)v - 127) / 2); sl_fx_apply(SL_P_MEL); }
    else if (cc == 7u) { sl_mix[SL_P_MEL] = (int8_t)(v >= 100u ? (int32_t)(v - 100u) * 12 / 27 : -40 + (int32_t)v * 40 / 100); slime_levels(); }
    else if ((cc == 73u || cc == 75u || cc == 72u) && sl_snd_entry(SL_P_MEL, sl_snd_of[SL_P_MEL])->eng != 9u) {
        if (!sl_env_on[SL_P_MEL]) { uint32_t i; static const uint8_t P[5] = {P_ATK, P_DEC, P_SUS, P_REL, P_GLIDE};
                                    for (i = 0; i < 5u; i++) sl_env_v[SL_P_MEL][i] = (uint8_t)clamp(sl_env_own(SL_P_MEL, P[i]), 0, 127); sl_env_on[SL_P_MEL] = 1; }
        sl_env_v[SL_P_MEL][cc == 73u ? 0 : cc == 75u ? 1 : 3] = (uint8_t)v;
        sl_env_put(SL_P_MEL);
    } else if (cc == 120u || cc == 123u) {
        uint32_t k;
        for (k = 0; k < SL_NQ; k++) { if (sl_off_q[k].on) sl_off_fire(&sl_off_q[k]); sl_off_q[k].on = sl_on_q[k].on = 0; }
        sl_panic_req = 1;
    }
}
#ifdef SL_WILD
#define SW_TAGGED(t, call) sw_let_go(t); sw_tag = (t); call; sw_tag = 0;
#else
#define SW_TAGGED(t, call) call;
#endif
static void sl_midi_in(void)
{
    while (mi_r != mi_w) {
        uint32_t pkt = midi_in_q[mi_r % MQ], st = (pkt >> 8) & 0xFFu, d1 = (pkt >> 16) & 0x7Fu, d2 = (pkt >> 24) & 0x7Fu;
        mi_r++;
        sl_mi_n++;
        if ((pkt & 15u) == 0xFu) {                                 /* the clock and the transport */
            if (!sl_mclk_in) continue;                             /* (the MIDI page: not followed) */
            if (st == 0xF8u) {
                sl_ext_at = sl_clock | 1u;
                if (!sl_ck_n) sl_ck_t0 = sl_clock;
                if (++sl_ck_n > 96u) {                             /* four beats of ticks: the tempo they keep. (Two before: the audio
                                                                    * interrupt works a half-buffer, 8 blocks, in one burst, so a tick
                                                                    * read in it carries any of those 8 blocks' clock: up to 0.6% over
                                                                    * one second, and 120 bpm came out 119 once the drums took longer:
                                                                    * midi-check, 2026-11-20. Over four beats: 0.3%.) */
                    uint32_t blocks = sl_clock - sl_ck_t0, bpm = blocks ? (uint32_t)(4.0f * 60.0f * (float)FS / ((float)CTL * (float)blocks) + 0.5f) : 0u;
                    if (bpm >= 40u && bpm <= 200u && bpm != (uint32_t)song.g[G_BPM]) song.g[G_BPM] = (int16_t)bpm;
                    sl_ck_n = 1u; sl_ck_t0 = sl_clock;
                }
            } else if (st == 0xFAu) { sl_ext_top = 1; sl_run = 1; }
            else if (st == 0xFBu) sl_run = 1;
            else if (st == 0xFCu) sl_run = 0;
            continue;
        }
        if ((st & 0xF0u) == 0x90u && d2) {
            if ((st & 15u) == (sl_mch[3] & 15u) && sl_mch[3] <= 15u) { sl_drum_hit(d1, d2); continue; }   /* the drums' channel: the kit */
            if (sl_min_ch && (st & 15u) != sl_min_ch - 1u) continue;   /* (the MIDI page: one channel in) */
            sl_mo_mute = 1; SW_TAGGED(SW_MIDI | d1, sl_note_in((int)d1, (int)d2)) sl_mo_mute = 0;   /* (always played: a page that takes the panel's keys
                                                                    * does not take MIDI's) */
        } else if ((st & 0xF0u) == 0xB0u && (!sl_min_ch || (st & 15u) == sl_min_ch - 1u)) sl_midi_cc(d1, d2);
#ifdef SL_WILD
        else if (((st & 0xF0u) == 0x80u || (st & 0xF0u) == 0x90u) && (!sl_min_ch || (st & 15u) == sl_min_ch - 1u)) sw_let_go(SW_MIDI | d1);
        else if ((st & 0xF0u) == 0xE0u && (!sl_min_ch || (st & 15u) == sl_min_ch - 1u)) { trk[SL_TRK_MEL].bend = (int16_t)((int32_t)(d1 | d2 << 7) - 8192); sw_bend = d1 | d2 << 7; }   /* (voice.c glides it; the wheel: +-2 semitones) */
#endif
    }
}
/* THE BOOT JINGLE, under the splash (slime_ui.c). Flah 2026-11-18: "a cool sound playing kinda like when u start a
 * gamecube or gameboy color"; 2026-11-21: "a little twinkly melody into a nice big open 7th chord that flows nicely",
 * after headphones slide onto the mascot's head and a little synth drops into his hands. Our own, neither console's: a
 * soft thud as he lands, a hi-hat's "tss" as the headphones click on, a rim's woody tok as the synth lands, then a
 * twinkle up and back down C major 7 on the melody's sound (a note every 100 ms, the stars pop with them), into a wide
 * C major 7 (C2 under C3 G3 E4 B4: open, the third and seventh up high) with the melody ringing E6, B6 and the 9th, D7,
 * over it as the name comes up. ms: after the splash starts (slime_ui.c's timeline: lands 380, headphones on 900, the
 * synth in his hands 1100, twinkle 1160.., the chord 2100). On the band's own sounds, so it is in the mix and under the
 * limiter like any note. A drum entry (SL_TRK_DRUM) plays the site's kit. (2026-11-25: the chord lets go 200 ms sooner: SMOOTH
 * EP and BIG MONO ring longer than RHODES and MONO BASS did, and their tail must be gone by 4.4 s: boot-check 4) */
typedef struct { uint16_t ms; uint8_t trk, note, vel; uint16_t hold; } sl_jn;
static const sl_jn SL_JINGLE[] = {
    {380, SL_TRK_BASS, 36, 70, 120}, {900, SL_TRK_DRUM, 42, 70, 0}, {1100, SL_TRK_DRUM, 37, 72, 0},
    {1160, SL_TRK_MEL, 79, 82, 150}, {1260, SL_TRK_MEL, 84, 84, 150}, {1360, SL_TRK_MEL, 88, 86, 150}, {1460, SL_TRK_MEL, 91, 88, 150},
    {1560, SL_TRK_MEL, 95, 92, 150}, {1660, SL_TRK_MEL, 93, 86, 150}, {1760, SL_TRK_MEL, 91, 84, 150}, {1860, SL_TRK_MEL, 88, 82, 150},
    {1960, SL_TRK_MEL, 86, 84, 150},
    {2100, SL_TRK_BASS, 36, 100, 1200}, {2100, SL_TRK_COMP, 48, 82, 1300}, {2100, SL_TRK_COMP, 55, 80, 1300},
    {2100, SL_TRK_COMP, 64, 80, 1300}, {2100, SL_TRK_COMP, 71, 80, 1300}, {2100, SL_TRK_MEL, 88, 86, 900},
    {2250, SL_TRK_MEL, 95, 78, 1000}, {2450, SL_TRK_MEL, 98, 64, 900},
};
#define SL_NJINGLE (sizeof SL_JINGLE / sizeof SL_JINGLE[0])
static volatile uint32_t sl_boot_ms;        /* when the splash started (fm1_ms; 0: not yet): the main loop sets it */
static uint8_t sl_jn_at;
static void sl_jingle(void)                 /* the audio interrupt: each note when its moment has come */
{
    while (sl_boot_ms && sl_jn_at < SL_NJINGLE) {
        const sl_jn *j = &SL_JINGLE[sl_jn_at];
        sl_ev off = {0};
        if (fm1_ms - sl_boot_ms < j->ms || (j->trk != SL_TRK_DRUM && sl_busy(j->trk))) return;   /* (its sound still loading: a moment later) */
        if (j->trk == SL_TRK_DRUM) { sl_drum_hit(j->note, j->vel); sl_jn_at++; continue; }
        sl_note_on(j->trk, j->note, j->vel, 0);
        off.trk = j->trk; off.note = j->note; off.at = sl_clock + sl_ms_to_block((double)j->hold);
        sl_push_off(off);
        sl_jn_at++;
    }
}
/* stopped: no notes fall due, but a key's note and the jingle's still end on time */
static void sl_offs_block(void)
{
    uint32_t i;
    for (i = 0; i < SL_NQ; i++)
        if (sl_off_q[i].on && (int32_t)(sl_clock - sl_off_q[i].at) >= 0) {
            sl_off_fire(&sl_off_q[i]);
            sl_off_q[i].on = 0;
        }
    sl_clock++;
}
/* THE AUDIO INTERRUPT'S PART (SLOOP's mixer calls it before each block it mixes): sounds chosen, keys, what is due */
static void slime_hook(uint32_t n)
{
    uint32_t k, keys;
#ifdef SL_SAB_BUSY
    { volatile uint32_t w; for (w = 0; w < (uint32_t)SL_SAB_BUSY; w++) { } }   /* (the sabotage build, -DSL_SAB_BUSY=N: a heavier
                                                            * audio interrupt, which stress.sh must catch) */
#endif
    if (!sl_started) {                                     /* the sounds and the levels (the tank and the band: the conductor) */
        sl_started = 1;
        sl_part_sound(SL_P_MEL, 0);                        /* KALIMBA, MONO BASS, RHODES: the "slime" sound set */
        slime_band_sounds();
        sl_fx_preset(SL_P_DRUMS, 0);
        slime_levels();
    }
    for (k = 0; k < 3u; k++)                               /* a part's new sound, once SLOOP's last fade is done */
        if (sl_snd_req[k] != 0xFFu && !sl_busy(k)) { sl_part_sound(k, sl_snd_req[k]); sl_snd_req[k] = 0xFF; if (sl_env_on[k]) sl_env_put(k); }
    sl_midi_in();
    sl_mdbg[0] = sl_mi_n; sl_mdbg[1] = sl_mo_n; sl_mdbg[2] = sl_mclk_n; sl_mdbg[3] = (uint32_t)song.g[G_BPM];   /* (fm1-emu's tests) */
    sl_mdbg[4] = sl_run; sl_mdbg[5] = (uint32_t)sl_tank.nb; sl_mdbg[6] = (uint32_t)sl_band.chord; sl_mdbg[7] = (uint32_t)(sl_band.hand_deg + 1);
    keys = sl_key_req;
    if (keys) {
        sl_key_req &= ~keys;                               /* (we are the interrupt: the main loop only ORs bits in, irq off) */
        for (k = 0; k < 27u; k++)
#ifdef SL_WILD
            if ((keys >> k) & 1u) { SW_TAGGED(SW_KEY | k, sl_key(k)) }
#else
            if ((keys >> k) & 1u) sl_key(k);
#endif
    }
#ifdef SL_WILD
    {   static uint32_t was; uint32_t now = fm1_in.notes & 0x7FFFFFFu, up = was & ~now; was = now;   /* a panel key let go */
        for (k = 0; up; k++, up >>= 1) if (up & 1u) sw_let_go(SW_KEY | k); }
#endif
    sl_jingle();
    sl_lrn_tick();
    if (sl_run != sl_was_run && !sl_ext_clock()) {         /* MIDI OUT's transport: START with the music, STOP with it */
        if (sl_run) { sl_clk_at = sl_clock + SL_LAT_BLOCKS; sl_clk_go = 1; }   /* (it sounds SL_LAT after the plan) */
        else { if (sl_clk_go == 2) sl_mo_rt(0xFCu); sl_clk_go = 0; }
    }
    if (!sl_run) {                                         /* stopped: what rings is let go, everything stands still */
        if (sl_was_run)
            for (k = 0; k < SL_NQ; k++) {
                if (sl_off_q[k].on) sl_off_fire(&sl_off_q[k]);
                sl_off_q[k].on = sl_on_q[k].on = 0;
            }
        sl_was_run = 0;
        for (k = 0; k < n; k += CTL)                       /* (before 2026-11-18 a key's note-off waited for PLAY: it hung) */
            sl_offs_block();
        return;
    }
    sl_was_run = 1;
    for (k = 0; k < n; k += CTL) {
        slime_play_block();
        if (sl_clk_go && !sl_ext_clock() && (int32_t)(sl_clock - sl_clk_at) >= 0) {   /* MIDI OUT's clock: 24 a beat */
            if (sl_clk_go == 1) { sl_mo_rt(0xFAu); sl_clk_go = 2; sl_clk_ph = 1.0f; }
            sl_clk_ph += 24.0f * (float)song.g[G_BPM] / 60.0f * (float)CTL / (float)FS;
            while (sl_clk_ph >= 1.0f) { sl_clk_ph -= 1.0f; sl_mo_rt(0xF8u); }
        }
    }
    for (k = 0; k < NVOICE; k++) {                         /* light the key of each note the melody rings */
        const voice_t *v = &trk[SL_TRK_MEL].v[k];
        if (v->active && v->gate && v->note >= 53u && v->note < 80u) sl_lit_until[v->note - 53u] = fm1_ms + 140u;
    }
}
/* THE CONDUCTOR (main loop: slime_poll calls it between every band of the screen): the tank and the band, ahead */
static uint8_t sl_conducting;
static void slime_conduct(void)
{
    uint32_t bars0;
    if (!sl_started) return;                               /* (the audio side sets the sounds up first) */
    if (!sl_conducting) {
        sl_conducting = 1;
        sl_reform_fn = sl_start_shape;
        slime_band_start(0, 0x5EED1234u);
        sl_start_shape();
        sl_sim = sl_clock;
    }
    if (sl_kit_req != 0xFFu) { sl_kit = (uint8_t)(sl_kit_req % (uint32_t)sh_band_nkits()); slime_set_kit(sl_kit); sl_kit_req = 0xFF; }
    if (sl_scale_req != 0xFFu) {                           /* a new scale reaches everything at once: the tank's walls (their notes, the
                                                            * same walls and notes in the air: 2026-12-14, it was a new tank), the
                                                            * progression (its degrees, made again from the new scale) */
        sl_scale = sl_scale_req % SL_NSCALE; sl_scale_req = 0xFF;
        sh_tank_reshape(&sl_tank, sl_tank.mo_k < 1.0 && sl_tank.mo_n ? sl_tank.mo_n : sl_tank.s.walls, sl_shard_now, sh_scale_by_id(SL_SCALES[sl_scale]));
        sh_band_cm_derive(&sl_band, sh_scale_by_id(SL_SCALES[sl_scale]));
    }
    if (sl_root_req) {
        int nr = sl_root + sl_root_req; sl_root_req = 0;
        sl_root = nr < 48 ? 48 : nr > 71 ? 71 : nr;
    }
    if (sl_reform_req) { sl_reform_req = 0; sl_reform_at_bar = 1; }
    if (sl_shape_req) {                                    /* a shape picked by hand: the walls glide into it, everything else goes on */
        sl_shape_req = 0;
        sl_shard_now = SW_SHARD(SL_SHAPE[sl_shape % SL_NSHAPE].shard ? SL_SHAPE[sl_shape % SL_NSHAPE].shard * 7919u + sl_seed++ : 0u);
        sh_tank_reshape(&sl_tank, sl_walls, sl_shard_now, 0);
        if (!sl_run) sh_tank_morph_finish(&sl_tank);       /* (stopped: no ticks to glide on; it shows at once) */
    }
    if (sl_melt_req) { sl_melt_req = 0; sl_auto_melted += (uint32_t)sh_tank_melt_autos(&sl_tank); }
    {   uint32_t i, a = 0; for (i = 0; i < (uint32_t)sl_tank.nb; i++) a += sl_tank.balls[i].autob ? 1u : 0u;
        sl_adbg[0] = a; if (a > sl_adbg[1]) sl_adbg[1] = a; sl_adbg[2] = sl_auto_melted; sl_adbg[3] = sl_auto_live(); }
    while (sl_ball_req) { sl_ball_req--; sh_tank_add_ball(&sl_tank); }
    if (sl_ext_top) { sl_ext_top = 0; sl_step = 0; sl_loop_at = (uint8_t)(sl_loop_bars ? sl_loop_bars - 1u : 0u); }   /* MIDI START */
    if (sl_panic_req) { sl_panic_req = 0; sl_tank.nb = 0; }   /* MIDI panic: the notes in the air go too */
    {   /* does this scale go off the 12 semitones (its notes go out over MIDI with a bend each) */
        const sh_scale *sc = sh_scale_by_id(SL_SCALES[sl_scale % SL_NSCALE]);
        int i, m = 0;
        for (i = 0; sc && i < sc->n; i++) { float c = sc->cents[i] / 100.0f; if (c - (float)(int)(c + 0.5f) > 0.01f || c - (float)(int)(c + 0.5f) < -0.01f) m = 1; }
        sl_micro = (uint8_t)m;
    }
    sl_band.journey = !sl_pinned ? sl_journey_bars((double)song.g[G_BPM]) : 0;
    sl_tank.s.spin = (double)sl_spin;
    if (sl_space_req) { sl_space_req = 0; sl_tank.s.space = sl_space ? SH_SPACE_PORTAL : SH_SPACE_NORMAL; }
    sl_tdbg[0] = (uint32_t)sl_tank.nb; sl_tdbg[1] = sl_reforms; sl_tdbg[2] = (uint32_t)sl_tank.s.space;
    sl_tdbg[3] = (uint32_t)(sl_tank.worm_open * 100.0);
    sl_tdbg[4] = (uint32_t)sl_tank.n; sl_tdbg[5] = (uint32_t)(sl_tank.mo_k * 100.0);
    sl_tdbg[6] = (uint32_t)(sl_liq_level * 1000.0f); sl_tdbg[7] = (uint32_t)(sl_wash * 1000.0f); sl_tdbg[10] = sl_stat.notes;
    sl_tdbg[11] = sl_swell_r; sl_tdbg[12] = (uint32_t)trk[SL_P_MEL].p[P_REL]; sl_tdbg[13] = (uint32_t)sl_env_own(SL_P_MEL, P_REL);
    sl_tank.s.auto_notes = sl_auto;
    sl_tank.s.busy = SL_BUSY[sl_dens % 5u] / 8.0;
    if (!sl_run) {                                         /* stopped: a new shape (walls, portals, scale) shows at once */
        if (sl_reform_at_bar && sl_reform_fn) { sl_reform_at_bar = 0; sl_reform_fn(); }
        return;
    }
    sl_fm_env_poll();                                      /* (an FM sound's own envelope, as the ENV page set it) */
    {   /* the swing wanders round the knob's with randomize DRUMS (the muffle went with the goo, 2026-12-01) */
        static uint32_t last;
        if (fm1_ms - last >= 20u) {
            sl_swing_tick(sl_ramt(SL_R_DRUMS), fm1_ms);
            last = fm1_ms;
        }
    }
    {   /* the liquid: how full the shape's life has made it, what the screen lets it be, onto the sound and the notes */
        static uint32_t last;
        uint32_t cyc = SL_CYCLE[sl_cycle % 4u];
        float bf = (float)sl_bars_shape + (float)(sl_step % 16u) / 16.0f, T = cyc ? bf / (float)cyc : 0.75f * (1.0f - expf(-bf / 32.0f));
        sl_liq_T = T > 1.0f ? 1.0f : T;
        sl_slime_morph(!SL_SAB_NOWASH, (double)sl_liq_level, last ? fm1_ms - last : 0u);
        last = fm1_ms;
        {   float st = (sl_liq_level - 0.35f) / 0.5f; sl_tank.liq = st < 0.0f ? 0.0 : st > 1.0f ? 1.0 : (double)st; }   /* the notes settle
                                                            * (the goo's "a full tank feels a touch heavier") */
    }
    bars0 = sl_stat.bars;
    slime_schedule(SL_AHEAD_BLOCKS);
    if (sl_stat.bars != bars0) { sl_bars_shape += sl_stat.bars - bars0; sl_beat_ms = fm1_ms; }
    /* the shape's life (SONG x2, "a new shape every N bars"; the web: the tank fills, bursts and reforms): at the next
     * downbeat. Randomize SHAPES: now and then sooner (5% a bar at full). A shape picked by hand stays. */
    {
        static uint32_t seen;
        int early = 0;
        if (seen != sl_stat.bars) { seen = sl_stat.bars; early = sl_ramt(SL_R_SHAPES) > 0.0f && sl_rnd01() < 0.05f * sl_ramt(SL_R_SHAPES); }
    if (!sl_reform_at_bar && (early || (SL_CYCLE[sl_cycle % 4u] && sl_bars_shape >= SL_CYCLE[sl_cycle % 4u]))) {
        static const uint8_t SHAPES[10] = {3, 2, 5, 11, 0, 4, 9, 1, 8, 12};   /* (SL_SHAPE: hexagon, pentagon, octagon, shard 6,
                                                            * triangle, heptagon, shard 4, square, dodecagon, shard 7) */
        if (!sl_hand_shape) {                              /* (one picked by hand stays: the slime only bursts and refills it) */
            sl_shape_set(SHAPES[sl_seed % 10u]);
            sl_space = (uint8_t)(sl_seed % 6u == 5u);      /* 1 reform in 6 is portal space (the web's auto: 1 in 3; Flah 2026-11-25: "the
                                                            * portals are literally way too often") */
        }
        sl_reform_at_bar = 1;
        sl_bars_shape = 0;
    }
    }
}
#endif
