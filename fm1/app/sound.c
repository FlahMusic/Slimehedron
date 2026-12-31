/* SPDX-License-Identifier: LicenseRef-FlahMusic */
/* Slimehedron for the FM-1: the sound engine (sound.h). Ours from the first line: the drums are the site's recipes
 * (slime_drums.c), the synth is the site's and the plugin's ideas (a voice, an envelope, a closing low-pass, a room whose
 * top dies first) written for a small chip, plus a two-pair FM voice for the bells, the mallets and the electric pianos.
 *
 * HOW A BLOCK IS MADE (sy_block, SY_CB samples): each synth part's voices into one line; its drive, its filter, its effect;
 * then its level and pan into the mix and its share into the delay and the room. The drums likewise, through their glue.
 * The delay and the room run at half the rate (22 kHz: neither has anything to say above 9 kHz, and it halves their cost).
 * A limiter that sees one block ahead ends it.
 * No libm here: the chip's lives in flash and costs a cache miss a call. */
#include <string.h>
#include "sound.h"
#define FS SY_FS
#define CTL SY_CB
#define PI2 6.283185307f
#ifndef SY_BIG                              /* the device puts the long lines in the memory past the first 96 KB */
#define SY_BIG
#endif
sy_part_t sy_p[SY_NPART];
sy_glob_t sy_g = {90, 6, 48, 44, 70, 30, 74, 0, 60, 1};
float sy_limit_worst = 1.0f;

/* what a block runs is SY_HOT: in RAM on the FM-1 (device_mem.h). It may call only SY_HOT or SY_IN code, never memset or
 * memcpy (they live in the flash), so its tables are plain data and its loops keep the compiler from making those calls */
#ifndef SY_HOT
#define SY_HOT
#endif
#define SY_IN static inline __attribute__((always_inline))
SY_IN void sy_zero(void *p, uint32_t bytes) { uint32_t *w = (uint32_t *)p, n = bytes >> 2; while (n--) { *w++ = 0; __asm__ volatile("" ::: "memory"); } }   /* whole words */
SY_IN void sy_same(float *d, const float *s) { uint32_t i; for (i = 0; i < CTL; i++) { d[i] = s[i]; __asm__ volatile("" ::: "memory"); } }

/* ---- small maths ---- */
SY_IN float log2_(float x)                  /* within 0.005 */
{
    union { float f; uint32_t u; } a;
    float m; int e;
    a.f = x; e = (int)((a.u >> 23) & 255u) - 128; a.u = (a.u & 0x7FFFFFu) | 0x3F800000u; m = a.f;
    return (float)e + (-0.34484843f * m + 2.02466578f) * m - 0.67487759f;
}
SY_IN float exp2_(float x)                  /* a quintic on the fraction: within 3e-6 of the ratio (pitches come from it) */
{
    union { float f; uint32_t u; } a;
    int i = (int)(x < 0.0f ? x - 1.0f : x);
    float f = x - (float)i;
    if (i < -126) return 0.0f;
    a.u = (uint32_t)(i + 127) << 23;
    return a.f * (1.0f + f * (0.69314718f + f * (0.24022651f + f * (0.05550411f + f * (0.00961813f + f * 0.00133336f)))));
}
float sy_log2(float x) { return log2_(x); }
float sy_exp2(float x) { return exp2_(x); }
#define DB(x) exp2_((x) * 0.16609640f)
SY_IN float sy_fall(float seconds)         /* what is left after one block of falling with this time constant: e^-(block / t) */
{
    return seconds <= 0.0001f ? 0.0f : exp2_(-1.44269504f * (float)CTL / ((float)FS * seconds));
}
SY_IN float sy_abs(float x) { return x < 0.0f ? -x : x; }
SY_IN float sy_soft(float x)               /* a rounded ceiling at +-1: straight to a third, then bending */
{
    float a = sy_abs(x);
    if (a <= 0.3333333f) return x;
    if (a >= 1.6666667f) return x < 0.0f ? -1.0f : 1.0f;
    a = 1.0f - (1.6666667f - a) * (1.6666667f - a) * 0.375f;
    return x < 0.0f ? -a : a;
}
#define SINE_N 1024u
static float sine_t[SINE_N + 1u];
SY_IN float sine(uint32_t ph)       /* a turn is 2^32 */
{
    uint32_t i = ph >> 22;
    float f = (float)(int32_t)((ph >> 6) & 0xFFFFu) * (1.0f / 65536.0f), a = sine_t[i];
    return a + (sine_t[i + 1u] - a) * f;
}
SY_IN float sin_turn(float t) { t -= (float)(int32_t)t; if (t < 0.0f) t += 1.0f; return sine((uint32_t)(int32_t)(t * 1073741824.0f) << 2); }

/* six sines in one voice, the odd ones left, the even ones right: noizyboi's (also Flah's), copied whole, its maths with it */
#define NZ_HOT SY_HOT
#include "nz_tones.c"

/* a filter with a low, a band and a high output that stays put while its pitch moves (the trapezoid state filter) */
typedef struct { float a, b; } sy_sv;
typedef struct { float a1, a2, a3, k; } sy_svc;
SY_IN void svc(sy_svc *c, float hz, float k)
{
    float w = (hz > 17000.0f ? 17000.0f : hz < 20.0f ? 20.0f : hz) / (float)(2 * FS), g = sin_turn(w) / sin_turn(w + 0.25f);
    c->a1 = 1.0f / (1.0f + g * (g + k)); c->a2 = g * c->a1; c->a3 = g * c->a2; c->k = k;
}

/* ---- the sounds ---- */
enum { M_FM, M_SUB, M_TONES };
enum { W_SINE, W_TRI, W_SAW, W_SQR };
typedef struct {
    const char *name;
    uint8_t model, env[5], drive, echo, space;
    /* M_FM: two pairs, each a sine bent by another: how loud, its pitch and its bender's (of the note), how bent, how much
     *       of that is left once it has fallen, how fast it falls (s); the second pair's own fall in loudness (s, 0: none)
     *       and how far it is out of tune (cents)
     * M_SUB: two waves (a wave, its level; the second also semitones and cents away), a sub sine, a tick of noise; the
     *       low-pass: Hz at middle C, resonance 0..1, how many octaves the note's start opens it, how fast that falls;
     *       the pulse's width
     * M_TONES: how many of the six are heard 0..1, how bell-like, how far each wobbles, the middle wobble's speed (Hz) */
    float lv1, c1, m1, i1, s1, d1, lv2, c2, m2, i2, d2, f2, det;
} sy_snd;
#define SUB(n, a, d, s, r, g, dr, ec, sp, w1, l1, w2, l2, st, ct, sub, tick, hz, res, oct, fd, pw) \
    {n, M_SUB, {a, d, s, r, g}, dr, ec, sp, w1, l1, w2, l2, st, ct, sub, tick, hz, res, oct, fd, pw}
static sy_snd MEL[] = {
    /*                 a   d  s   r  g   dr ec  sp   lv1   c1    m1     i1    s1    d1     lv2   c2    m2     i2   d2     f2    det */
    {"kalimba",  M_FM, {0, 100, 0,  92, 0}, 0, 24, 36, 0.92f, 1.0f, 5.40f, 1.10f, 0.0f, 0.035f, 0.16f, 5.40f, 1.0f,  0.0f, 0.05f, 0.09f, 0.0f},
    {"marimba",  M_FM, {0,  92, 0,  86, 0}, 0, 20, 34, 0.95f, 1.0f, 3.99f, 0.75f, 0.0f, 0.030f, 0.20f, 3.99f, 9.1f,  0.7f, 0.03f, 0.05f, 0.0f},
    {"glocken",  M_FM, {0, 108, 0, 102, 0}, 0, 22, 44, 0.70f, 2.0f, 5.40f, 0.80f, 0.1f, 0.120f, 0.30f, 5.52f, 1.0f,  0.2f, 0.10f, 0.22f, 0.0f},
    {"music box", M_FM, {0, 105, 0, 100, 0}, 0, 26, 42, 0.85f, 2.0f, 7.00f, 0.45f, 0.0f, 0.040f, 0.22f, 6.01f, 1.0f, 0.3f, 0.05f, 0.16f, 3.0f},
    {"celesta",  M_FM, {0, 103, 0,  97, 0}, 0, 20, 42, 0.85f, 1.0f, 4.00f, 0.55f, 0.1f, 0.150f, 0.32f, 4.00f, 1.0f,  0.1f, 0.10f, 0.30f, 2.0f},
    {"harp",     M_FM, {0, 104, 0, 100, 0}, 0, 20, 44, 0.90f, 1.0f, 1.00f, 1.35f, 0.1f, 0.180f, 0.18f, 2.00f, 3.0f,  0.8f, 0.05f, 0.25f, 1.5f},
    {"pluck",    M_FM, {0,  98, 0,  86, 0}, 0, 30, 32, 0.90f, 1.0f, 2.00f, 1.90f, 0.05f, 0.090f, 0.20f, 1.00f, 3.0f,  1.2f, 0.06f, 0.20f, 6.0f},
    {"thumb piano", M_FM, {0, 97, 0, 90, 0}, 6, 24, 34, 0.95f, 1.0f, 6.27f, 0.90f, 0.0f, 0.022f, 0.12f, 2.76f, 1.0f, 0.3f, 0.05f, 0.12f, 0.0f},
    SUB("soft keys", 14, 104, 40, 92, 0, 0, 20, 38, W_TRI, 0.8f, W_SINE, 0.35f, 12, 4, 0.2f, 0.04f, 1500, 0.10f, 1.2f, 0.25f, 0.5f),
    SUB("game lead", 0, 92, 70, 70, 0, 0, 28, 24, W_SQR, 0.55f, W_SQR, 0.25f, 12, 5, 0.0f, 0.0f, 6500, 0.05f, 0.6f, 0.10f, 0.25f),
    {"tine",     M_FM, {0, 106, 10, 88, 0}, 0, 22, 38, 0.90f, 1.0f, 1.00f, 0.60f, 0.3f, 0.500f, 0.22f, 1.00f, 14.0f, 0.9f, 0.04f, 0.18f, 4.0f},
    {"bell",     M_FM, {0, 113, 0, 108, 0}, 0, 22, 50, 0.75f, 1.0f, 3.50f, 1.20f, 0.2f, 0.500f, 0.35f, 2.76f, 1.41f, 0.6f, 0.30f, 0.50f, 3.0f},
    {"glass harp", M_FM, {30, 110, 50, 104, 0}, 0, 20, 52, 0.80f, 1.0f, 2.00f, 0.28f, 0.8f, 0.600f, 0.28f, 3.00f, 1.0f, 0.15f, 0.40f, 0.0f, 5.0f},
    {"six tones", M_TONES, {4, 108, 26, 100, 0}, 0, 22, 44, 0.55f, 0.0f, 0.75f, 0.9f},
};
static sy_snd BASS[] = {
    SUB("round bass", 0, 94, 45, 58, 0, 8, 0, 6, W_SAW, 0.55f, W_SQR, 0.35f, 0, 6, 0.75f, 0.05f, 420, 0.18f, 2.2f, 0.10f, 0.5f),
    {"e bass",   M_FM, {0,  98, 40, 58, 0}, 0, 0, 6, 1.0f, 1.0f, 1.00f, 1.60f, 0.35f, 0.120f, 0.25f, 1.00f, 3.0f,  1.0f, 0.04f, 0.09f, 0.0f},
    SUB("mono bass", 0, 96, 70, 56, 0, 0, 0, 4, W_SQR, 0.60f, W_SAW, 0.25f, 0, 8, 0.65f, 0.00f, 520, 0.12f, 1.6f, 0.16f, 0.5f),
    SUB("sub bass",  4, 104, 90, 62, 0, 10, 0, 0, W_SINE, 1.0f, W_TRI, 0.22f, 0, 0, 0.0f, 0.03f, 900, 0.0f, 0.5f, 0.05f, 0.5f),
    SUB("funk bass", 0, 88, 25, 50, 0, 18, 0, 4, W_SAW, 0.70f, W_SQR, 0.20f, 12, 3, 0.55f, 0.10f, 380, 0.45f, 3.0f, 0.07f, 0.5f),
    SUB("saw bass",  0, 98, 65, 58, 0, 12, 0, 6, W_SAW, 0.60f, W_SAW, 0.50f, 0, 13, 0.55f, 0.00f, 700, 0.15f, 1.8f, 0.18f, 0.5f),
    {"fm bass",  M_FM, {0,  95, 30, 56, 0}, 0, 0, 4, 1.0f, 1.0f, 2.00f, 2.20f, 0.15f, 0.080f, 0.20f, 1.00f, 1.0f,  1.5f, 0.10f, 0.20f, 0.0f},
    {"bass guitar", M_FM, {0, 100, 20, 58, 0}, 10, 0, 8, 0.95f, 1.0f, 1.00f, 1.15f, 0.25f, 0.260f, 0.20f, 2.00f, 5.0f, 0.9f, 0.02f, 0.10f, 0.0f},
    SUB("buzz bass", 0, 98, 60, 58, 0, 20, 0, 4, W_SQR, 0.60f, W_SAW, 0.45f, 0, 4, 0.50f, 0.00f, 480, 0.60f, 2.4f, 0.22f, 0.3f),
    SUB("game bass", 0, 90, 80, 48, 0, 0, 0, 0, W_TRI, 0.95f, W_SQR, 0.12f, 0, 0, 0.0f, 0.00f, 3000, 0.0f, 0.4f, 0.05f, 0.5f),
    SUB("deep bass", 2, 100, 75, 62, 24, 24, 0, 6, W_SAW, 0.50f, W_SAW, 0.45f, -12, 9, 0.60f, 0.00f, 300, 0.35f, 2.0f, 0.30f, 0.5f),
};
static sy_snd CHORD[] = {
    {"soft ep",  M_FM, {2, 108, 30, 84, 0}, 0, 14, 40, 0.90f, 1.0f, 1.00f, 0.55f, 0.35f, 0.700f, 0.16f, 1.00f, 14.0f, 0.5f, 0.04f, 0.16f, 5.0f},
    {"e piano",  M_FM, {0, 106, 25, 80, 0}, 6, 14, 36, 0.90f, 1.0f, 1.00f, 1.00f, 0.3f, 0.400f, 0.20f, 1.00f, 7.0f,  0.6f, 0.05f, 0.20f, 4.0f},
    {"bright ep", M_FM, {0, 106, 25, 80, 0}, 0, 16, 38, 0.80f, 1.0f, 1.00f, 0.70f, 0.4f, 0.600f, 0.34f, 1.00f, 14.0f, 1.0f, 0.10f, 0.40f, 7.0f},
    {"reed piano", M_FM, {0, 104, 30, 76, 0}, 16, 12, 34, 0.90f, 1.0f, 2.00f, 0.85f, 0.4f, 0.300f, 0.20f, 3.00f, 1.0f,  0.4f, 0.10f, 0.25f, 0.0f},
    {"house piano", M_FM, {0, 102, 15, 72, 0}, 0, 14, 36, 0.80f, 1.0f, 3.00f, 1.00f, 0.2f, 0.200f, 0.35f, 2.00f, 5.0f, 0.9f, 0.10f, 0.30f, 6.0f},
    SUB("poly brass", 22, 100, 70, 76, 0, 0, 14, 36, W_SAW, 0.45f, W_SAW, 0.45f, 0, 11, 0.0f, 0.0f, 900, 0.12f, 2.0f, 0.35f, 0.5f),
    SUB("dream stab", 0, 96, 20, 84, 0, 0, 26, 44, W_SAW, 0.45f, W_SQR, 0.35f, 7, 6, 0.0f, 0.04f, 1100, 0.30f, 2.4f, 0.14f, 0.4f),
    SUB("80s poly", 6, 102, 55, 86, 0, 0, 18, 40, W_SQR, 0.40f, W_SAW, 0.45f, 0, 14, 0.0f, 0.0f, 1400, 0.16f, 1.4f, 0.30f, 0.35f),
    SUB("soft keys", 14, 104, 45, 88, 0, 0, 14, 40, W_TRI, 0.8f, W_SINE, 0.30f, 12, 5, 0.1f, 0.03f, 1200, 0.08f, 1.0f, 0.25f, 0.5f),
    {"log keys", M_FM, {0,  96, 0, 80, 0}, 0, 20, 34, 0.92f, 1.0f, 4.00f, 0.95f, 0.0f, 0.060f, 0.22f, 2.76f, 1.0f, 0.4f, 0.04f, 0.08f, 0.0f},
};
#define N(a) ((uint8_t)(sizeof a / sizeof a[0]))
const uint8_t SY_NSOUND[3] = {N(MEL), N(BASS), N(CHORD)};
SY_IN const sy_snd *snd(uint32_t part, uint32_t i) { return part == SY_MEL ? &MEL[i % N(MEL)] : part == SY_BASS ? &BASS[i % N(BASS)] : &CHORD[i % N(CHORD)]; }
#include "sound_trim.h"          /* sy_sound_db: each sound's level, measured so that a part is as loud on any of them */
const char *sy_sound_name(uint32_t part, uint32_t i) { return snd(part, i)->name; }

/* ---- the voices ---- */
#define NVOICE 16u
static const uint8_t V0[4] = {0, 6, 8, 16};   /* melody 6, bass 2, chords 8 */
typedef struct {
    uint8_t on, part, note, held, choke, tag;
    const sy_snd *s;
    float gain;                             /* the sound's trim, the velocity */
    float vel, semi, semi0;                 /* 0..1; the pitch wanted and the one now (glide), semitones */
    float env, last, tail;                  /* the envelope now; the last sample out; a stolen voice's, faded over a block */
    float idx1, idx2, amp2, fen, tick;
    float p1, p2;
    uint32_t ph[4], age;
    sy_sv f;
    uint8_t stage;                          /* 0 rising, 1 falling, 2 let go */
} sy_voice;
static sy_voice sv[NVOICE];
static tn_t sv_tn[6];                        /* the melody voices' six tones each */
static tn_look_t tn_l = {-1.0f, 0.0f, {0}, {0}};
static uint32_t sy_age;
static float sy_last_semi[3], sy_bend[3];
static uint32_t sy_rng = 0x9E3779B9u;
SY_IN float noise1(void) { sy_rng ^= sy_rng << 13; sy_rng ^= sy_rng >> 17; sy_rng ^= sy_rng << 5; return (float)(int32_t)sy_rng * (1.0f / 2147483648.0f); }

void sy_on(uint32_t part, uint32_t note, float cents, uint32_t vel)
{
    uint32_t i, best = V0[part % 3u];
    float worst = 1e9f;
    sy_voice *v;
    part %= 3u;
    for (i = V0[part]; i < V0[part + 1u]; i++) {
        float w;
        v = &sv[i];
        if (v->on && (part == SY_BASS || v->note == note)) { v->held = 0; v->choke = 1; v->stage = 2; }   /* struck again: the old one damped */
        w = !v->on ? -1.0f : v->env * v->gain * (v->held ? 4.0f : 1.0f);   /* the quietest goes first, a held one last */
        if (w < worst) { worst = w; best = i; }
    }
    v = &sv[best];
    {
        float tail = v->on ? v->last : 0.0f;
        memset(v, 0, sizeof *v);
        v->tail = tail;
    }
    v->on = 1; v->part = (uint8_t)part; v->note = (uint8_t)note; v->held = 1; v->age = ++sy_age;
    v->s = snd(part, sy_p[part].sound);
    v->vel = (float)vel * (1.0f / 127.0f);
    v->gain = DB(sy_sound_db[part][sy_p[part].sound % SY_NSOUND[part]]) * (0.25f + 0.75f * v->vel) * v->vel;
    v->semi = (float)note + cents * 0.01f;
    v->semi0 = sy_p[part].env[SY_GLIDE] && sy_last_semi[part] > 0.0f ? sy_last_semi[part] : v->semi;
    sy_last_semi[part] = v->semi;
    v->idx1 = 1.0f; v->idx2 = 1.0f; v->amp2 = 1.0f; v->fen = 1.0f; v->tick = v->s->model == M_SUB ? v->s->d1 : 0.0f;
    v->p1 = 0.0f; v->p2 = 0.37f;
    if (v->s->model == M_TONES && best < 6u) tn_start(&sv_tn[best], v->age);
}
void sy_off(uint32_t part, uint32_t note)
{
    uint32_t i;
    for (i = V0[part % 3u]; i < V0[part % 3u + 1u]; i++) if (sv[i].on && sv[i].held && sv[i].note == note) { sv[i].held = 0; sv[i].stage = 2; }
}
void sy_quiet(void) { uint32_t i; for (i = 0; i < NVOICE; i++) if (sv[i].on) { sv[i].held = 0; sv[i].stage = 2; sv[i].choke = 1; } }
uint32_t sy_keys_ringing(uint32_t lowest, uint32_t n)
{
    uint32_t i, m = 0;
    for (i = V0[0]; i < V0[1]; i++) if (sv[i].on && sv[i].held && sv[i].note >= lowest && sv[i].note < lowest + n) m |= 1u << (sv[i].note - lowest);
    return m;
}
SY_IN float env_s(uint32_t v) { return 0.002f * exp2_((float)v * (1.0f / 12.0f)); }   /* 0..127: 2 ms .. 3 s */

/* one voice, a block, added to o (its left; side: what its right has more). All its levels glide across the block, so nothing steps */
static SY_HOT void voice_block(sy_voice *v, float *o, float *side)
{
    const sy_snd *s = v->s;
    const sy_part_t *p = &sy_p[v->part];
    float e0 = v->env, e1, a, da, hz, step, tl = v->tail;
    uint32_t i;
    /* the envelope at the block's end */
    if (v->stage == 0) {
        e1 = e0 + (float)CTL / ((float)FS * 0.6f * env_s(p->env[SY_ATK]));
        if (e1 >= 1.0f) { e1 = 1.0f; v->stage = 1; }
    } else if (v->stage == 1) {
        float su = (float)p->env[SY_SUS] * (1.0f / 127.0f);
        su *= su;
        e1 = su + (e0 - su) * sy_fall(env_s(p->env[SY_DEC]) * 0.3f);
    } else e1 = e0 * sy_fall(v->choke ? 0.006f : env_s(p->env[SY_REL]) * 0.3f);
    if (v->stage && e1 < 0.0002f) { e1 = 0.0f; v->on = 0; }
    v->env = e1;
    a = e0 * v->gain; da = (e1 * v->gain - a) * (1.0f / (float)CTL);
    if (v->semi0 != v->semi) {                /* the glide */
        v->semi0 = v->semi + (v->semi0 - v->semi) * sy_fall(env_s(p->env[SY_GLIDE]) * 0.4f);
        if (sy_abs(v->semi0 - v->semi) < 0.005f) v->semi0 = v->semi;
    }
    hz = 440.0f * exp2_((v->semi0 + sy_bend[v->part] - 69.0f) * (1.0f / 12.0f));
    step = hz * (1.0f / (float)FS);
    v->tail = 0.0f;
    if (s->model == M_TONES) {
        float l[TN_CHUNK], r[TN_CHUNK];
        uint32_t k;
        tn_look(&tn_l, s->lv1, s->c1);
        for (k = 0; k < CTL; k += TN_CHUNK) {
            tn_run(&sv_tn[v - sv], &tn_l, 0, step, 0, s->m1, s->i1 * (1.0f / (float)FS), 0.707f, l, r);
            for (i = 0; i < TN_CHUNK; i++) {
                float t = tl * (1.0f - (float)(int32_t)(k + i) * (1.0f / (float)CTL));
                o[k + i] += v->last = l[i] * a + t;
                side[k + i] += (r[i] - l[i]) * a;
                a += da;
            }
        }
    } else if (s->model == M_FM) {
        const float T = 268435456.0f / PI2;   /* radians to 2^28ths of a turn (shifted to 2^32 after) */
        float track = exp2_((60.0f - v->semi) * (1.0f / 30.0f)), bite = 0.35f + 0.65f * v->vel;   /* high notes and soft ones: rounder */
        float k1, k2, x1, x2, dx1, dx2, b, db, l1 = s->lv1, l2;
        uint32_t c1 = v->ph[0], m1 = v->ph[1], c2 = v->ph[2], m2 = v->ph[3], sc1, sm1, sc2, sm2;
        float t2 = s->det != 0.0f ? exp2_(s->det * (1.0f / 1200.0f)) : 1.0f, turn = step * 4294967296.0f;
#define STEP(r) ((r) * step < 0.49f ? (uint32_t)((r) * turn) : 0u)
        if (track > 1.4f) track = 1.4f;
        sc1 = STEP(s->c1); sm1 = STEP(s->c1 * s->m1); sc2 = STEP(s->c2 * t2); sm2 = STEP(s->c2 * s->m2);
        if (!sc1) l1 = 0.0f;
        l2 = sc2 ? s->lv2 : 0.0f;
        k1 = sy_fall(s->d1); k2 = sy_fall(s->d2);
        x1 = (s->s1 + (1.0f - s->s1) * v->idx1) * (sm1 ? s->i1 : 0.0f) * track * bite * T; v->idx1 *= k1;
        dx1 = ((s->s1 + (1.0f - s->s1) * v->idx1) * (sm1 ? s->i1 : 0.0f) * track * bite * T - x1) * (1.0f / (float)CTL);
        x2 = v->idx2 * (sm2 ? s->i2 : 0.0f) * track * bite * T; v->idx2 *= k2; dx2 = (v->idx2 * (sm2 ? s->i2 : 0.0f) * track * bite * T - x2) * (1.0f / (float)CTL);
        b = v->amp2 * l2; if (s->f2 > 0.0f) v->amp2 *= sy_fall(s->f2);
        db = (v->amp2 * l2 - b) * (1.0f / (float)CTL);
        for (i = 0; i < CTL; i++) {
            float y = l1 * sine(c1 + ((uint32_t)(int32_t)(sine(m1) * x1) << 4)) + b * sine(c2 + ((uint32_t)(int32_t)(sine(m2) * x2) << 4));
            c1 += sc1; m1 += sm1; c2 += sc2; m2 += sm2; x1 += dx1; x2 += dx2; b += db;
            o[i] += v->last = y * a + tl * (1.0f - (float)(int32_t)i * (1.0f / (float)CTL));
            a += da;
        }
        v->ph[0] = c1; v->ph[1] = m1; v->ph[2] = c2; v->ph[3] = m2;
    } else {
        /* the fields under their second names: see sy_snd */
        uint32_t w1 = (uint32_t)s->lv1, w2 = (uint32_t)s->m1;
        float l1 = s->c1, l2 = s->i1, sub = s->lv2, st2 = step * exp2_(s->s1 * (1.0f / 12.0f) + s->d1 * (1.0f / 1200.0f));
        float cut, pw = s->det, i1 = 1.0f / step, i2, p1 = v->p1, p2 = v->p2, za = v->f.a, zb = v->f.b, tick = v->tick, tk = 0.0f;
        uint32_t ps = v->ph[0], ds = (uint32_t)(step * 0.5f * 4294967296.0f);
        sy_svc c;
        if (v->part != SY_BASS) ds <<= 1;    /* the bass's sub is an octave under it; a melody's is at the note */
        i2 = 1.0f / st2;
        if (v->fen > 0.0005f) v->fen *= sy_fall(s->f2);
        cut = s->m2 * exp2_((v->semi - 60.0f) * (v->part == SY_BASS ? 0.0f : 1.0f / 24.0f) + s->d2 * v->fen * (0.4f + 0.6f * v->vel));
        svc(&c, cut, 2.0f - 1.8f * s->i2);
        (void)tick;
        for (i = 0; i < CTL; i++) {
            float x, y, v3, v1, v2;
            uint32_t k;
            x = 0.0f;
            for (k = 0; k < 2u; k++) {
                float ph = k ? p2 : p1, d = k ? st2 : step, inv = k ? i2 : i1, lv = k ? l2 : l1;
                uint32_t w = k ? w2 : w1;
                if (lv != 0.0f) {
                    if (w == W_SAW) {
                        y = 2.0f * ph - 1.0f;
                        if (ph < d) { float q = ph * inv - 1.0f; y += q * q; } else if (ph > 1.0f - d) { float q = (ph - 1.0f) * inv + 1.0f; y -= q * q; }
                    } else if (w == W_SQR) {  /* two edges, each rounded over a sample */
                        float q2 = ph + 1.0f - pw; if (q2 >= 1.0f) q2 -= 1.0f;
                        y = ph < pw ? 1.0f : -1.0f;
                        if (ph < d) { float q = ph * inv - 1.0f; y -= q * q; } else if (ph > 1.0f - d) { float q = (ph - 1.0f) * inv + 1.0f; y += q * q; }
                        if (q2 < d) { float q = q2 * inv - 1.0f; y += q * q; } else if (q2 > 1.0f - d) { float q = (q2 - 1.0f) * inv + 1.0f; y -= q * q; }
                        y -= 2.0f * pw - 1.0f;
                    } else if (w == W_TRI) y = ph < 0.5f ? 4.0f * ph - 1.0f : 3.0f - 4.0f * ph;
                    else y = sine((uint32_t)(int32_t)(ph * 1073741824.0f) << 2);
                    x += y * lv;
                }
                ph += d; if (ph >= 1.0f) ph -= 1.0f;
                if (k) p2 = ph; else p1 = ph;
            }
            if (sub != 0.0f) { x += sub * sine(ps); ps += ds; }
            if (v->idx1 > 0.001f && s->c2 > 0.0f) { tk = noise1() * v->idx1 * s->c2 * 4.0f; v->idx1 *= 0.992f; x += tk; }   /* the tick: 3 ms of noise */
            v3 = x - zb; v1 = c.a1 * za + c.a2 * v3; v2 = zb + c.a2 * za + c.a3 * v3;
            za = 2.0f * v1 - za; zb = 2.0f * v2 - zb;
            o[i] += v->last = v2 * a + tl * (1.0f - (float)(int32_t)i * (1.0f / (float)CTL));
            a += da;
        }
        v->p1 = p1; v->p2 = p2; v->f.a = za; v->f.b = zb; v->ph[0] = ps;
    }
}

/* ---- the drums ---- */
#define sl_exp2 exp2_
#define sl_log2 log2_
#include "slime_drums.c"

/* THE DRUM BUS, the site's (index.html initDrums): a light glue compressor (3.2:1, an 8 dB knee, 4 ms, 120 ms), a touch of
 * body at 180 Hz and a dip at 3.8 kHz, where the melody lives. Each kit's threshold is as far under its own loudest hit as
 * the site's is (the peaks measured in the browser 2026-11-18 and on this bus 2026-11-20), and it follows the drums' level. */
typedef struct { float b0, b1, b2, a1, a2, z1[2], z2[2]; } sy_biq;
static sy_biq bus_body, bus_dip;
static float bus_gr;
float sy_glue_peak, sy_glue_worst, sy_glue_scale = 1.0f, sy_pres_db = -8.5f;
static const float BUS_THR[11] = {0.5873f, 0.2051f, 0.3706f, 0.3079f, 1.1012f, 0.5234f, 0.4096f, 0.4419f, 0.7671f, 0.6814f, 0.1632f};   /* at drums 100 */
static void peq(sy_biq *q, float f0, float db, float Q)
{
    float A = exp2_(db * 0.08304820f), w = f0 / (float)FS, al = sin_turn(w) / (2.0f * Q), c = sin_turn(w + 0.25f), a0 = 1.0f + al / A;
    q->b0 = (1.0f + al * A) / a0; q->b1 = -2.0f * c / a0; q->b2 = (1.0f - al * A) / a0; q->a1 = q->b1; q->a2 = (1.0f - al / A) / a0;
    q->z1[0] = q->z1[1] = q->z2[0] = q->z2[1] = 0.0f;
}
static SY_HOT void biq(sy_biq *q, uint32_t ch, float *x)
{
    float z1 = q->z1[ch], z2 = q->z2[ch];
    uint32_t i;
    for (i = 0; i < CTL; i++) { float in = x[i], y = q->b0 * in + z1; z1 = q->b1 * in - q->a1 * y + z2; z2 = q->b2 * in - q->a2 * y; x[i] = y; }
    q->z1[ch] = z1; q->z2[ch] = z2;
}
static SY_HOT void drum_bus(float *l, float *r)
{
    static const float GK = 8.0f, GS = 1.0f / 3.2f - 1.0f;
    static float up, down;
    float pk = 0.0f, over, want, thr = BUS_THR[sy_g.kit % 11u] * sy_glue_scale * (float)sy_g.drums * 0.01f, g0, step;
    uint32_t i;
    if (up == 0.0f) { up = 1.0f - sy_fall(0.004f); down = 1.0f - sy_fall(0.120f); }
    for (i = 0; i < CTL; i++) { float a = sy_abs(l[i]), b = sy_abs(r[i]); if (a > pk) pk = a; if (b > pk) pk = b; }
    if (pk > sy_glue_peak) sy_glue_peak = pk;
    over = pk > 0.00003f && thr > 0.00003f ? 6.02059991f * log2_(pk / thr) : -99.0f;
    want = 2.0f * over < -GK ? 0.0f : 2.0f * over > GK ? GS * over : GS * (over + GK * 0.5f) * (over + GK * 0.5f) / (2.0f * GK);
    g0 = DB(bus_gr);
    bus_gr += (want - bus_gr) * (want < bus_gr ? up : down);
    if (bus_gr < sy_glue_worst) sy_glue_worst = bus_gr;
    step = (DB(bus_gr) - g0) * (1.0f / (float)CTL);
    biq(&bus_body, 0, l); biq(&bus_dip, 0, l); biq(&bus_body, 1, r); biq(&bus_dip, 1, r);
    for (i = 0; i < CTL; i++) { g0 += step; l[i] *= g0; r[i] *= g0; }
}

/* ---- a part's drive, filter and effect ---- */
#define FX_N 1024u                          /* 23 ms: the chorus's and the flanger's line, a part */
typedef struct {
    float filt;                             /* where the filter is (it glides to where it is wanted) */
    sy_sv f[2];
    float gl, gr, gs, ge;                   /* the gains now: left, right, to the room, to the delay */
    float lfo, ap[2][4], hold[2], cnt, fb;
    uint32_t w;
    uint8_t kind, clean;
} sy_strip;
static sy_strip st[SY_NPART];
static int16_t fx_line[SY_NPART][FX_N] SY_BIG;
SY_IN float tri(float t) { t -= (float)(int32_t)t; return t < 0.5f ? 4.0f * t - 1.0f : 3.0f - 4.0f * t; }
#define REF 5.0f                            /* a part sits near -14 dBFS: what the shapers call full */

static SY_HOT void part_drive(float *x, uint32_t d)
{
    float k = (float)d * (1.0f / 127.0f), g = REF * (0.6f + 11.0f * k * k), mk = 1.0f / (REF * (0.6f + 2.2f * k)), wet = k < 0.12f ? k * (1.0f / 0.12f) : 1.0f;
    uint32_t i;
    for (i = 0; i < CTL; i++) x[i] += (sy_soft(x[i] * g) * mk - x[i]) * wet;
}
static SY_HOT void part_filter(sy_strip *s, uint32_t ch, float *x, float f)
{
    sy_svc c;
    float za = s->f[ch].a, zb = s->f[ch].b;
    uint32_t i;
    int hp = f > 0.0f;
    svc(&c, hp ? 25.0f * exp2_(f * (1.0f / 63.0f) * 7.6f) : 17000.0f * exp2_(f * (1.0f / 64.0f) * 7.0f), 1.15f);
    for (i = 0; i < CTL; i++) {
        float in = x[i], v3 = in - zb, v1 = c.a1 * za + c.a2 * v3, v2 = zb + c.a2 * za + c.a3 * v3;
        za = 2.0f * v1 - za; zb = 2.0f * v2 - zb;
        x[i] = hp ? in - c.k * v1 - v2 : v2;
    }
    s->f[ch].a = za; s->f[ch].b = zb;
}
/* the effect: l and r both hold the part (the same signal, unless it is the drums) */
static SY_HOT void part_effect(uint32_t part, float *l, float *r, uint32_t kind, uint32_t amount)
{
    sy_strip *s = &st[part];
    int16_t *ln = fx_line[part];
    float a = (float)amount * (1.0f / 127.0f);
    uint32_t i, k;
    if (s->kind != kind) { s->kind = (uint8_t)kind; sy_zero(ln, FX_N * sizeof *ln); sy_zero(s->ap, sizeof s->ap); s->fb = 0.0f; s->cnt = 0.0f; }
    if (kind == SY_FX_CHORUS || kind == SY_FX_FLANGER) {
        int ch = kind == SY_FX_CHORUS;
        float base = ch ? 420.0f : 60.0f, dep = ch ? 60.0f + 220.0f * a : 50.0f * a, rate = (ch ? 0.55f : 0.18f) * (float)CTL / (float)FS, wet = ch ? 0.25f + 0.45f * a : 0.5f + 0.2f * a, fb = ch ? 0.0f : 0.72f * a;
        float d0 = base + dep * tri(s->lfo), e0 = base + dep * tri(s->lfo + (ch ? 0.5f : 0.25f)), d1, e1, dry = 1.0f - 0.35f * wet;
        s->lfo += rate; if (s->lfo >= 1.0f) s->lfo -= 1.0f;
        d1 = (base + dep * tri(s->lfo) - d0) * (1.0f / (float)CTL); e1 = (base + dep * tri(s->lfo + (ch ? 0.5f : 0.25f)) - e0) * (1.0f / (float)CTL);
        for (i = 0; i < CTL; i++) {
            float in = (l[i] + r[i]) * 0.5f + s->fb * fb, x = in * 16384.0f, y0, y1, fr; uint32_t q;
            ln[s->w & (FX_N - 1u)] = (int16_t)(x > 32767.0f ? 32767.0f : x < -32767.0f ? -32767.0f : x);
            q = (uint32_t)d0; fr = d0 - (float)(int32_t)q; k = s->w - q; y0 = (float)ln[k & (FX_N - 1u)]; y0 += ((float)ln[(k - 1u) & (FX_N - 1u)] - y0) * fr;
            q = (uint32_t)e0; fr = e0 - (float)(int32_t)q; k = s->w - q; y1 = (float)ln[k & (FX_N - 1u)]; y1 += ((float)ln[(k - 1u) & (FX_N - 1u)] - y1) * fr;
            y0 *= 1.0f / 16384.0f; y1 *= 1.0f / 16384.0f; s->fb = y0;
            l[i] = l[i] * dry + y0 * wet; r[i] = r[i] * dry + y1 * wet;
            s->w++; d0 += d1; e0 += e1;
        }
    } else if (kind == SY_FX_PHASER) {       /* four all-passes a side, swept in opposite directions */
        for (k = 0; k < 2u; k++) {
            float *x = k ? r : l, *z = s->ap[k], hz = 300.0f * exp2_((tri(s->lfo + (k ? 0.5f : 0.0f)) + 1.0f) * (0.6f + 1.2f * a)), t = PI2 * 0.5f * hz / (float)FS, c = (t - 1.0f) / (t + 1.0f), wet = 0.3f + 0.4f * a, fb = 0.5f * a;
            for (i = 0; i < CTL; i++) {
                float in = x[i] + z[3] * fb * 0.5f, y = in; uint32_t q;
                for (q = 0; q < 4u; q++) { float o = c * y + z[q]; z[q] = y - c * o; y = o; }
                x[i] = x[i] * (1.0f - wet * 0.5f) + y * wet;
            }
        }
        s->lfo += 0.22f * (float)CTL / (float)FS; if (s->lfo >= 1.0f) s->lfo -= 1.0f;
    } else if (kind == SY_FX_CRUSH) {        /* fewer steps, held longer */
        float n = 1.0f + 9.0f * a * a, q = 0.0008f * exp2_(a * 6.5f), iq = 1.0f / q;
        for (i = 0; i < CTL; i++) {
            s->cnt += 1.0f;
            if (s->cnt >= n) { s->cnt -= n; s->hold[0] = q * (float)(int32_t)(l[i] * iq + (l[i] < 0.0f ? -0.5f : 0.5f)); s->hold[1] = q * (float)(int32_t)(r[i] * iq + (r[i] < 0.0f ? -0.5f : 0.5f)); }
            l[i] = s->hold[0]; r[i] = s->hold[1];
        }
    } else {                                 /* warm, fuzz, fold: the part bent, its loudness held */
        float g = REF * (kind == SY_FX_FUZZ ? 1.0f + 20.0f * a * a : kind == SY_FX_FOLD ? 0.7f + 3.2f * a : 0.7f + 3.5f * a);
        float mk = 1.0f / (REF * (kind == SY_FX_FUZZ ? 1.3f + 2.6f * a : kind == SY_FX_FOLD ? 1.0f + 0.9f * a : 0.75f + 1.6f * a));
        for (k = 0; k < (part == SY_DRUM ? 2u : 1u); k++) {
            float *x = k ? r : l;
            for (i = 0; i < CTL; i++) {
                float y = x[i] * g;
                if (kind == SY_FX_WARM) y = sy_soft(y + 0.18f) - 0.18f;
                else if (kind == SY_FX_FUZZ) { y = sy_soft(y * 1.6f + 0.25f); y = sy_soft(y * 1.4f) - 0.33f; }
                else { y = y * 0.5f + 0.25f; y -= (float)(int32_t)y; if (y < 0.0f) y += 1.0f; y = y < 0.5f ? 4.0f * y - 1.0f : 3.0f - 4.0f * y; }
                x[i] = y * mk;
            }
            if (kind != SY_FX_WARM || 1) {   /* the bias they leave, taken out */
                float z = s->ap[k][0];
                for (i = 0; i < CTL; i++) { z += (x[i] - z) * 0.0012f; x[i] -= z; }
                s->ap[k][0] = z;
            }
        }
        if (part != SY_DRUM) { sy_same(r, l); s->ap[1][0] = s->ap[0][0]; }   /* one signal on both sides: bent once */
    }
}

/* ---- the delay and the room, at half the rate ---- */
#define HB (CTL / 2u)
#define DL_N 40000u                          /* 1.8 s at 22 kHz: two bounces of up to 0.9 s */
static int16_t dl[DL_N] SY_BIG;
static uint32_t dl_w;
static float dl_t = 8000.0f, dl_lp, dl_hp;
const char *const SY_DTIME_NAME[SY_NDTIME] = {"1/4", "1/8", "1/16", "1/32", "1/8 t", "1/16 t", "1/8 .", "1/16 .", "1/4 ."};
static const float DT_BEATS[SY_NDTIME] = {1.0f, 0.5f, 0.25f, 0.125f, 0.33333333f, 0.16666667f, 0.75f, 0.375f, 1.5f};
#define RV_L 8u
static const uint16_t RV_LEN[RV_L] = {601, 691, 773, 877, 971, 1069, 1171, 1289};   /* primes, 27..58 ms: no two ring together */
static const uint16_t RV_DIF[3] = {113, 181, 283};
static float rv[7442 + 8] SY_BIG, rv_d[577 + 8] SY_BIG, rv_z[RV_L];
static float rv_pre[512];                   /* 16 ms before the room answers */
static uint32_t rv_at[RV_L], rv_da[3], rv_pw;
static float dn_e, dn_s, up_z[4];
static uint32_t quiet_n;
#define DEN 1e-9f
static SY_HOT void delay_room(const float *es, const float *ss, float *l, float *r)
{
    float e[HB], s[HB], ol[HB], or_[HB], pk = 0.0f;
    uint32_t i, k;
    for (i = 0; i < HB; i++) {               /* down: a gentle three-point low-pass, every other sample */
        e[i] = 0.25f * dn_e + 0.5f * es[2u * i] + 0.25f * es[2u * i + 1u]; dn_e = es[2u * i + 1u];
        s[i] = 0.25f * dn_s + 0.5f * ss[2u * i] + 0.25f * ss[2u * i + 1u]; dn_s = ss[2u * i + 1u];
    }
    {   /* the delay: one line, the left tap at one time, the right at two, the second fed back: it bounces */
        float t = DT_BEATS[sy_g.dtime % SY_NDTIME] * 60.0f / (float)(sy_g.bpm < 40 ? 40 : sy_g.bpm) * (float)(FS / 2), fb = (float)sy_g.repeats * (0.85f / 120.0f), step;
        while (t > (float)(DL_N / 2u - 64u)) t *= 0.5f;   /* (too long for the line at a slow tempo: half of it, still on the beat) */
        fb *= fb > 0.0f ? 1.0f : 0.0f;
        step = (t - dl_t) * 0.02f / (float)HB;             /* a new time slides in, like tape */
        if (sy_abs(t - dl_t) < 0.5f) { dl_t = t; step = 0.0f; }
        for (i = 0; i < HB; i++) {
            float a, b, f1, x; uint32_t q1, p1, q2, p2;
            dl_t += step;
            q1 = (uint32_t)dl_t; f1 = dl_t - (float)(int32_t)q1;
            p1 = dl_w + DL_N - q1; if (p1 >= DL_N) p1 -= DL_N;
            q2 = q1 * 2u + (f1 >= 0.5f ? 1u : 0u); p2 = dl_w + DL_N - q2; if (p2 >= DL_N) p2 -= DL_N;
            a = (float)dl[p1]; a += ((float)dl[p1 ? p1 - 1u : DL_N - 1u] - a) * f1;
            b = (float)dl[p2];
            a *= 1.0f / 16384.0f; b *= 1.0f / 16384.0f;
            dl_lp += (b - dl_lp) * 0.55f; dl_hp += (dl_lp - dl_hp) * 0.03f;   /* each bounce a little darker and thinner */
            x = (e[i] + (dl_lp - dl_hp) * fb) * 16384.0f;
            dl[dl_w] = (int16_t)(x > 32767.0f ? 32767.0f : x < -32767.0f ? -32767.0f : x);
            if (++dl_w >= DL_N) dl_w = 0;
            ol[i] = a; or_[i] = b;
            s[i] += (a + b) * 0.12f;         /* the echoes are in the room too */
        }
    }
    {   /* the room: eight lines feeding each other (a Householder mix), each losing its top on every trip */
        float secs = 0.5f * exp2_((float)sy_g.size * (3.0f / 127.0f)), g[RV_L], damp = 0.20f + 0.75f * (1.0f - (float)sy_g.damp * (1.0f / 127.0f));
        uint32_t base[RV_L], o = 0;
        for (k = 0; k < RV_L; k++) { base[k] = o; o += RV_LEN[k]; g[k] = exp2_(-9.96578f * (float)RV_LEN[k] / ((float)(FS / 2) * secs)); }
        for (i = 0; i < HB; i++) {
            float x, sum = 0.0f, y[RV_L], a, b; uint32_t dbase = 0;
            rv_pre[rv_pw & 511u] = s[i]; x = rv_pre[(rv_pw - 353u) & 511u] + DEN; rv_pw++;
            for (k = 0; k < 3u; k++) {       /* the first scatter */
                float *d = &rv_d[dbase + rv_da[k]], z = *d, in = x + z * 0.62f;
                *d = in; x = z - in * 0.62f;
                if (++rv_da[k] >= RV_DIF[k]) rv_da[k] = 0;
                dbase += RV_DIF[k];
            }
            for (k = 0; k < RV_L; k++) { y[k] = rv[base[k] + rv_at[k]]; rv_z[k] += (y[k] - rv_z[k]) * damp; sum += rv_z[k] * g[k]; }
            sum *= 2.0f / (float)RV_L;
            for (k = 0; k < RV_L; k++) { rv[base[k] + rv_at[k]] = rv_z[k] * g[k] - sum + ((k & 1u) ? -x : x); if (++rv_at[k] >= RV_LEN[k]) rv_at[k] = 0; }
            a = y[0] - y[2] + y[4] - y[6]; b = y[1] - y[3] + y[5] - y[7];
            ol[i] += a * 0.36f; or_[i] += b * 0.36f;
        }
    }
    for (i = 0; i < HB; i++) {               /* up: between two samples, their middle, then rounded */
        float a = ol[i], b = or_[i];
        float m;
        m = (up_z[0] + a) * 0.5f; l[2u * i] += (up_z[2] + m) * 0.5f; l[2u * i + 1u] += (m + a) * 0.5f; up_z[2] = a; up_z[0] = a;
        m = (up_z[1] + b) * 0.5f; r[2u * i] += (up_z[3] + m) * 0.5f; r[2u * i + 1u] += (m + b) * 0.5f; up_z[3] = b; up_z[1] = b;
        a = sy_abs(a); b = sy_abs(b); if (a > pk) pk = a; if (b > pk) pk = b;
    }
    if (pk > 0.0002f) quiet_n = 0; else if (quiet_n < 100000u) quiet_n++;
}
int sy_silent(void) { return quiet_n > 100u; }

/* ---- the count-in's click ---- */
static float ck_a, ck_p, ck_d;
void sy_click(int strong) { ck_a = strong ? 0.30f : 0.20f; ck_p = 0.0f; ck_d = (strong ? 1760.0f : 1320.0f) / (float)FS; }

void sy_drum(uint32_t note, uint32_t vel) { sd_queue_hit(note, vel); }
void sy_sends_of(uint32_t part, uint8_t *drive, uint8_t *echo, uint8_t *space)
{
    const sy_snd *s = snd(part, sy_p[part % 3u].sound);
    *drive = s->drive; *echo = s->echo; *space = s->space;
}
void sy_sound(uint32_t part, uint32_t i)
{
    sy_part_t *p = &sy_p[part % 3u];
#ifdef SL_SAB_SIX                            /* a test build: the melody is always the dearest sound (stress.sh) */
    if (part % 3u == SY_MEL) i = 13;
#endif
    p->sound = (uint8_t)(i % SY_NSOUND[part % 3u]);
    memcpy(p->env, snd(part % 3u, i)->env, sizeof p->env);
    p->filt = 0; p->kind = p->amount = 0;
    sy_sends_of(part % 3u, &p->drive, &p->echo, &p->space);
}
void sy_init(void)
{
    uint32_t i;
    for (i = 0; i <= SINE_N; i++) {          /* the sine: a quarter turn's series, folded (no libm) */
        uint32_t q = i & 511u, m = q > 256u ? 512u - q : q;
        float x = (float)(int32_t)m * (PI2 / 1024.0f), x2 = x * x, y = x * (1.0f + x2 * (-1.0f / 6.0f + x2 * (1.0f / 120.0f + x2 * (-1.0f / 5040.0f + x2 * (1.0f / 362880.0f - x2 * (1.0f / 39916800.0f))))));
        sine_t[i] = (i & 512u) ? -y : y;
    }
    peq(&bus_body, 180.0f, 2.2f, 0.7f); peq(&bus_dip, 3800.0f, sy_pres_db, 0.8f);
    for (i = 0; i < SY_NPART; i++) { memset(&sy_p[i], 0, sizeof sy_p[i]); sy_p[i].level = 100; }
    for (i = 0; i < 3u; i++) sy_sound(i, 0);
    sy_p[SY_DRUM].space = 14; sy_p[SY_DRUM].echo = 0;
}

/* ---- the block ---- */
static float duck = 0.0f, lim_g = 1.0f, la_l[CTL], la_r[CTL];
SY_HOT void sy_block(float *outl, float *outr)
{
    float ml[CTL], mr[CTL], es[CTL], ss[CTL], x[CTL], y[CTL], side[CTL], duck0, duck1;
    uint32_t i, k, p;
    sy_zero(ml, sizeof ml); sy_zero(mr, sizeof mr); sy_zero(es, sizeof es); sy_zero(ss, sizeof ss);
    duck0 = duck;
    if (sd_kick) { sd_kick = 0; duck = 1.0f; } else duck *= 0.9925f;   /* ~95 ms */
    duck1 = duck;
    for (p = 0; p < SY_NPART; p++) {
        const sy_part_t *c = &sy_p[p];
        sy_strip *s = &st[p];
        float g, gl, gr, ge, gs, dl0, dr0, de0, ds0, pan = (float)c->pan * (1.0f / 64.0f), dk0 = 1.0f, dks = 0.0f;
        int busy = 0, two = p == SY_DRUM;       /* two: its left and right differ */
        sy_zero(x, sizeof x);
        if (p == SY_DRUM) {
            sy_zero(y, sizeof y);
            busy = sd_block(x, y);
            g = 1.0f;
        } else {
            float want = (float)c->bend * (2.0f / 8192.0f);
            sy_bend[p] += (want - sy_bend[p]) * 0.08f;
            for (k = V0[p]; k < V0[p + 1u]; k++) if (sv[k].on && sv[k].s->model == M_TONES) two = 1;
            if (two) sy_zero(side, sizeof side);
            for (k = V0[p]; k < V0[p + 1u]; k++) if (sv[k].on || sv[k].tail != 0.0f) { voice_block(&sv[k], x, side); busy = 1; }
            if (two) for (i = 0; i < CTL; i++) y[i] = x[i] + side[i];
            g = DB((float)(c->level - 100) * 0.5f);
        }
        if (busy) s->clean = 0; else if (s->clean < 250u) s->clean++;
        if (s->clean >= 250u) { s->gl = s->gr = s->gs = s->ge = 0.0f; s->filt = (float)c->filt; continue; }   /* long done: nothing to work on */
        if (c->mute) g = 0.0f;
        if (p != SY_DRUM && c->drive) { part_drive(x, c->drive); if (two) part_drive(y, c->drive); }
        s->filt += ((float)c->filt - s->filt) * 0.12f;
        if (sy_abs((float)c->filt - s->filt) < 0.05f) s->filt = (float)c->filt;
        if (sy_abs(s->filt) > 0.4f) { part_filter(s, 0, x, s->filt); if (two) part_filter(s, 1, y, s->filt); else s->f[1] = s->f[0]; }
        else s->f[0].a = s->f[0].b = s->f[1].a = s->f[1].b = 0.0f;
        if (!two) sy_same(y, x);
        if (c->kind && c->amount) part_effect(p, x, y, c->kind, c->amount); else s->kind = 0;
        if (p == SY_DRUM && sy_g.drum_bus) drum_bus(x, y);
        /* its gains, glided across the block */
        gl = g * (pan > 0.0f ? 1.0f - pan : 1.0f); gr = g * (pan < 0.0f ? 1.0f + pan : 1.0f);
        ge = (float)c->echo * (1.0f / 127.0f); ge = g * ge * ge * 0.9f; gs = (float)c->space * (1.0f / 127.0f); gs = g * gs * gs * 1.1f;
        dl0 = (gl - s->gl) * (1.0f / (float)CTL); dr0 = (gr - s->gr) * (1.0f / (float)CTL); de0 = (ge - s->ge) * (1.0f / (float)CTL); ds0 = (gs - s->gs) * (1.0f / (float)CTL);
        if (p != SY_DRUM && sy_g.punch) { float d = (float)sy_g.punch * (0.75f / 127.0f); dk0 = 1.0f - d * duck0; dks = (duck0 - duck1) * d * (1.0f / (float)CTL); }
        gl = s->gl; gr = s->gr; ge = s->ge; gs = s->gs;
        for (i = 0; i < CTL; i++) {
            float a = x[i], b = y[i], m;
            gl += dl0; gr += dr0; ge += de0; gs += ds0; dk0 += dks;
            m = (a + b) * 0.5f;
            ml[i] += a * gl * dk0; mr[i] += b * gr * dk0; es[i] += m * ge; ss[i] += m * gs;
        }
        s->gl = gl; s->gr = gr; s->ge = ge; s->gs = gs;
    }
    delay_room(es, ss, ml, mr);
    if (ck_a > 0.0005f) for (i = 0; i < CTL; i++) { float t = ck_a * sin_turn(ck_p); ck_p += ck_d; ck_a *= 0.9975f; ml[i] += t; mr[i] += t; }
    {   /* the limiter: this block's peak decides the gain the block before it leaves with */
        float pk = 0.0f, want, g0 = lim_g, dg;
        for (i = 0; i < CTL; i++) { float a = sy_abs(ml[i]), b = sy_abs(mr[i]); if (!(a < 100.0f)) ml[i] = a = 0.0f; if (!(b < 100.0f)) mr[i] = b = 0.0f; if (a > pk) pk = a; if (b > pk) pk = b; }
        want = pk > 0.86f ? 0.86f / pk : 1.0f;
        lim_g = want < lim_g ? want : lim_g + (want - lim_g) * 0.009f;   /* back over ~80 ms */
        if (lim_g < sy_limit_worst) sy_limit_worst = lim_g;
        dg = (lim_g - g0) * (1.0f / (float)CTL);
        for (i = 0; i < CTL; i++) { g0 += dg; outl[i] = la_l[i] * g0; outr[i] = la_r[i] * g0; la_l[i] = ml[i]; la_r[i] = mr[i]; }
    }
}
