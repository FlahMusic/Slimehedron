/* SPDX-License-Identifier: LicenseRef-noizyboi
 * A voice made of many sines: see nz_tones.h. */
#include "nz_tones.h"
static float WS[8] = { 0.62f, 1.0f, 1.71f, 0.79f, 1.37f, 2.23f, 1.13f, 1.93f };   /* the wobbles' speeds: no two in step */

NZ_HOT void tn_look(tn_look_t *l, float shape, float bell)
{
    const int again = l->shape < 0.0f || nz_absf(bell - l->bell) > 0.0005f || (bell == 0.0f && l->bell != 0.0f);
    if (!again && nz_absf(shape - l->shape) < 0.0005f) return;
    float pw[8];
    const float reach = 1.0f + (float)TN_N * shape * (1.6f - 0.6f * shape), p = 1.7f - 1.35f * shape;
    float sq = 1e-9f, n;
    l->shape = shape;
    /* (k + 1) ^ -p: only the primes need working out */
    pw[0] = 1.0f; pw[1] = nz_exp2(-p); pw[2] = nz_exp2(-1.5849625f * p); pw[4] = nz_exp2(-2.3219281f * p); pw[6] = nz_exp2(-2.8073549f * p);
    pw[3] = pw[1] * pw[1]; pw[5] = pw[1] * pw[2]; pw[7] = pw[3] * pw[1];
    for (int k = 0; k < TN_N; k++) {
        const float kk = (float)(k + 1), in = nz_clampf(reach - (float)k, 0.0f, 1.0f);
        l->a[k] = k && in <= 0.0f ? 0.0f : in * pw[k];
        if (again) l->m[k] = kk * nz_sqrt(1.0f + 0.03f * bell * bell * (kk * kk - 1.0f));      /* a stiff string's, then a bell's */
        sq += l->a[k] * l->a[k];
    }
    if (again) l->bell = bell;
    n = 1.0f / nz_sqrt(sq);
    for (int k = 0; k < TN_N; k++) l->a[k] *= n;
}
#define TN_LOW 1e-4f                      /* a silent tone still turns, this small (-80 dB): it can grow again */
void tn_start(tn_t *t, uint32_t seed)
{
    t->turn = seed;
    for (int k = 0; k < TN_N; k++) {                                  /* the tones set off at different places: no spike at the start */
        const float q = nz_wrap1(0.618034f * (float)k * (float)(k + 1));
        t->c[k] = TN_LOW * nz_cos1(q); t->s[k] = TN_LOW * nz_sin1(q); t->w[k] = nz_wrap1(0.754878f * (float)(k + 1) + 0.569840f * (float)seed);
        t->g[k] = 0.0f; t->r[k] = 0.0f; t->d[k] = 0.0f; t->m[k] = (float)(k + 1);
    }
}
/* 16 samples of one tone, PUT into its side or added to what is there (the first of a side is put: nothing to clear or add) */
#define PUT(i, x) o[i] = (x)
#define ADD(i, x) o[i] += (x)
#define TURN(OUT, a, n, last) s += (a) * c; c -= n * s; OUT(last, c);
#define BENT(OUT) for (uint32_t j = 0; j < 2u; j++, o += 8) { \
        const float q = nz_minf(x * bend[j], 1.6f), q2 = q * q; \
        const float h = q * (0.5f + q2 * (0.0416667f + q2 * 0.0041667f)), n = q * (1.0f - q2 * (0.1666667f - q2 * 0.0083333f)), h2 = h + h; \
        c *= r; s *= r; \
        TURN(OUT, h, n, 0) TURN(OUT, h2, n, 1) TURN(OUT, h2, n, 2) TURN(OUT, h2, n, 3) TURN(OUT, h2, n, 4) TURN(OUT, h2, n, 5) TURN(OUT, h2, n, 6) TURN(OUT, h2, n, 7) \
        s += h * c; }
#define PLAIN(OUT) for (uint32_t j = 0; j < 2u; j++, o += 8) { \
        c *= r; s *= r; \
        TURN(OUT, e, e, 0) TURN(OUT, e, e, 1) TURN(OUT, e, e, 2) TURN(OUT, e, e, 3) TURN(OUT, e, e, 4) TURN(OUT, e, e, 5) TURN(OUT, e, e, 6) TURN(OUT, e, e, 7) }
NZ_HOT void tn_run(tn_t *t, const tn_look_t *l, const float *push, float f, const float *bend, float wob, float rate, float one, float *odd, float *even)
{
    const uint32_t now = t->turn++ & 7u;
    uint32_t had = 0u;                                                /* the sides with something in them: bit 0 odd, bit 1 even */
    for (uint32_t k = 0; k < TN_N; k++) {
        const float x = NZ_TAU * nz_minf(f * t->m[k], 0.45f), e = x * (1.0f - x * x * 0.0416667f * (1.0f - x * x * 0.0125f));   /* 2 sin(x / 2) */
        float c = t->c[k], s = t->s[k], r = t->r[k];
        if (k == now) {                                               /* its wobble, a tone a chunk, round every eighth (3 ms); between, its size glides */
            const float w = t->w[k] = nz_wrap1(t->w[k] + rate * WS[k] * (8.0f * TN_CHUNK)), sn = nz_sin1(w), co = nz_cos1(w);
            t->d[k] += ((push ? 1.0f - push[k] : 0.0f) - t->d[k]) * 0.15f;  /* (glides, some 20 ms: straight there, a push every 20 ms ticked) */
            const float up = l->a[k] * (1.0f - t->d[k]) * (1.0f - (k ? 0.85f : 0.4f) * wob * (0.5f - 0.5f * sn)) * nz_clampf((0.42f - f * l->m[k]) * 10.0f, 0.0f, 1.0f);
            float z = c * c + s * s - (bend ? 0.0f : e * c * s);      /* how big it is, squared: this also takes out what rounding and bends add */
            if (!(z > 1e-10f && z < 100.0f)) { c = TN_LOW; s = 0.0f; z = TN_LOW * TN_LOW; }
            t->g[k] = up;
            if (up <= TN_LOW && z < 4.0f * TN_LOW * TN_LOW) r = 0.0f;   /* (silent: not worked out) */
            else { const float u = nz_maxf(up, TN_LOW); r = nz_exp2(nz_clampf(nz_log2(u * u / z), -8.0f, 8.0f) * (1.0f / 32.0f)); }
            t->r[k] = r;
            t->m[k] = l->m[k] * (1.0f + 0.007f * wob * wob * co);     /* up to 12 cents */
        }
        if (r == 0.0f) { t->c[k] = c; t->s[k] = s; continue; }
        float *o = k & 1u ? even : odd;                               /* (k from 0: tone 1 is odd) */
        const uint32_t side = 1u << (k & 1u);
        /* bent: a true turn, which keeps its size however the speed jumps: three shears, tan(q/2), sin q, tan(q/2), the last of one
         * turn and the first of the next done as one. One speed for 8 samples, their mean: the phase is exact at each eighth */
        if (had & side) { if (bend) { BENT(ADD) } else { PLAIN(ADD) } }
        else if (bend) { BENT(PUT) } else { PLAIN(PUT) }
        had |= side;
        t->c[k] = c; t->s[k] = s;
        if (k == 0u) { for (uint32_t i = 0; i < TN_CHUNK; i++) odd[i] = even[i] = one * odd[i]; had = 3u; }
    }
    if (!(had & 1u)) for (uint32_t i = 0; i < TN_CHUNK; i++) odd[i] = 0.0f;
    if (!(had & 2u)) for (uint32_t i = 0; i < TN_CHUNK; i++) even[i] = 0.0f;
}
