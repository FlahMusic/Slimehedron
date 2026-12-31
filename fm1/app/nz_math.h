/* SPDX-License-Identifier: LicenseRef-noizyboi
 * noizyboi — small float helpers. Single precision only (pi32v2 FPU: no double, no FMA).
 * No libm in the audio path. */
#ifndef NZ_MATH_H
#define NZ_MATH_H
#include <stdint.h>

/* helpers always inlined: the device runs the render from RAM, which may not call out to flash (fm1-base PLAT_RAM_CODE) */
#define NZ_INLINE static inline __attribute__((always_inline))

#define NZ_PI  3.14159265f
#define NZ_TAU 6.28318531f

NZ_INLINE float nz_absf(float x) { return x < 0.0f ? -x : x; }
NZ_INLINE float nz_clampf(float x, float a, float b) { x = x > a ? x : a; return x < b ? x : b; }   /* -> maxss/minss */
NZ_INLINE float nz_lerpf(float a, float b, float t) { return a + (b - a) * t; }
NZ_INLINE float nz_maxf(float a, float b) { return a > b ? a : b; }
NZ_INLINE float nz_minf(float a, float b) { return a < b ? a : b; }

/* wrap to [0,1) for any |x| < 2^31 (branchless: the compare becomes 0.0 or 1.0) */
NZ_INLINE float nz_wrap1(float x)
{
    float f = x - (float)(int32_t)x;
    return f + (float)(f < 0.0f);
}

/* sin(2*pi*ph), ph in cycles. Parabola + one refinement step, max error ~0.001. */
NZ_INLINE float nz_sin1(float ph)
{
    float x = nz_wrap1(ph) - 0.5f;                /* [-0.5,0.5): sin(2*pi*ph) = -sin(2*pi*x) */
    float y = 8.0f * x - 16.0f * x * nz_absf(x);  /* ~sin(2*pi*x) */
    y = 0.225f * (y * nz_absf(y) - y) + y;
    return -y;
}
NZ_INLINE float nz_cos1(float ph) { return nz_sin1(ph + 0.25f); }

/* soft clip: tanh-like Pade, exact +-1 at |x| >= 3 */
NZ_INLINE float nz_tanh(float x)
{
    if (x > 3.0f) return 1.0f;
    if (x < -3.0f) return -1.0f;
    float x2 = x * x;
    return x * (27.0f + x2) / (27.0f + 9.0f * x2);
}

/* 2^x for x in about [-24, 24]: integer part by bit shift of the exponent, fraction by polynomial. Degree 5, fitted
 * for least maximum relative error with p(1) = 2 exactly (0.6.0): within 0.0003 cent in float, and continuous at every
 * octave (the old Taylor series was 1.3 cents flat just under each octave and jumped there) */
NZ_INLINE float nz_exp2(float x)
{
    if (x < -24.0f) x = -24.0f;
    if (x > 24.0f) x = 24.0f;
    int32_t i = (int32_t)x;
    if ((float)i > x) i--;
    float f = x - (float)i;                        /* [0,1) */
    float p = 1.0f + f * (0.69315173f + f * (0.24015934f + f * (0.055818575f + f * (0.0089910161f + f * 0.0018793411f))));
    union { float f; uint32_t u; } v;
    v.u = (uint32_t)(i + 127) << 23;
    return p * v.f;
}

/* log2 for x > 0, to ~1e-8 octave (0.00001 cent): exponent from the bits, the mantissa m in [0.707, 1.414) by the
 * series ln m = 2 (s + s^3/3 + ... + s^9/9), s = (m-1)/(m+1). For tuning maths, not the audio path (a division) */
NZ_INLINE float nz_log2(float x)
{
    union { float f; uint32_t u; } b = {x};
    int32_t e = (int32_t)((b.u >> 23) & 255u) - 127;
    b.u = (b.u & 0x007FFFFFu) | 0x3F800000u;       /* m in [1, 2) */
    if (b.f > 1.41421356f) { b.f *= 0.5f; e++; }
    float s = (b.f - 1.0f) / (b.f + 1.0f), s2 = s * s;
    float ln = 2.0f * s * (1.0f + s2 * (0.33333333f + s2 * (0.2f + s2 * (0.14285714f + s2 * 0.11111111f))));
    return (float)e + ln * 1.44269504f;
}

/* a 32-bit phase (a whole cycle = 2^32) as 0..1: its top 24 bits, exact in float */
NZ_INLINE float nz_u2f(uint32_t p) { return (float)(p >> 8) * (1.0f / 16777216.0f); }

/* sqrt for x >= 0 (bit estimate + 2 Newton steps); for per-block use, not per sample */
NZ_INLINE float nz_sqrt(float x)
{
    if (x <= 0.0f) return 0.0f;
    union { float f; uint32_t u; } v;
    v.f = x;
    v.u = (v.u >> 1) + 0x1FC00000u;
    v.f = 0.5f * (v.f + x / v.f);
    v.f = 0.5f * (v.f + x / v.f);
    return v.f;
}

/* xorshift32 noise, [-1,1) */
NZ_INLINE float nz_noise(uint32_t *s)
{
    uint32_t x = *s;
    x ^= x << 13; x ^= x >> 17; x ^= x << 5;
    *s = x;
    return (float)(int32_t)x * (1.0f / 2147483648.0f);
}

/* one-pole coefficient for a time constant in samples */
NZ_INLINE float nz_onepole_k(float tau_samples) { return tau_samples < 1.0f ? 1.0f : 1.0f / tau_samples; }

#endif
