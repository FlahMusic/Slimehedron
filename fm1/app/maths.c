/* SPDX-License-Identifier: LicenseRef-FlahMusic */
/* Slimehedron for the FM-1: the maths our code needs, single precision, for the chip's FPU (no square root, no double).
 * Each is a range reduction and the function's own series, long enough that what is left out is under a float's last
 * bits. Checked against the pc's library by tests/maths-check.c. The base's image only: a pc has its own. */
#ifndef PLAT_HOST
#ifndef MATHS_CHECK
#include <math.h>
#endif
typedef union { float f; uint32_t u; int32_t i; } fbits;
float floorf(float x)
{
    int32_t i; float t;
    if (!(x < 8388608.0f && x > -8388608.0f)) return x;
    i = (int32_t)x; t = (float)i;
    return t > x ? t - 1.0f : t;
}
float ceilf(float x) { return -floorf(-x); }
float truncf(float x) { return x < 0.0f ? -floorf(-x) : floorf(x); }
float roundf(float x) { float a = x < 0.0f ? -x : x, t = floorf(a); if (a - t >= 0.5f) t += 1.0f; return x < 0.0f ? -t : t; }
long lroundf(float x) { return (long)roundf(x); }
float sqrtf(float x)                        /* a guess from the exponent, three steps of Newton */
{
    fbits b; float y;
    if (!(x > 0.0f)) return 0.0f;
    b.f = x; b.u = 0x1FBD1DF5u + (b.u >> 1); y = b.f;
    y = 0.5f * (y + x / y); y = 0.5f * (y + x / y);
    return 0.5f * (y + x / y);
}
float hypotf(float x, float y) { return sqrtf(x * x + y * y); }
float fmodf(float x, float y)
{
    float a = fabsf(x), b = fabsf(y), r;
    if (!(b > 0.0f) || !isfinite(a)) return 0.0f;
    if (a < b) return x;
    r = a - b * floorf(a / b);
    if (r < 0.0f) r += b;
    if (r >= b) r -= b;
    return x < 0.0f ? -r : r;
}
float nextafterf(float x, float y)
{
    fbits b;
    if (x == y) return y;
    if (x == 0.0f) { b.u = y > 0.0f ? 1u : 0x80000001u; return b.f; }
    b.f = x;
    if ((x < y) == (x > 0.0f)) b.u++; else b.u--;
    return b.f;
}
/* sine and cosine: the nearest quarter turn off (pi/2 in three parts, so the difference keeps its bits), then the series */
static float quarter(float x, int32_t *q)
{
    float k = floorf(x * 0.63661977f + 0.5f);
    *q = (int32_t)k;
    x -= k * 1.5703125f; x -= k * 4.83751297e-4f;
    return x - k * 7.54978995e-8f;
}
static float s_ser(float x) { float z = x * x; return x + x * z * (-1.6666667e-1f + z * (8.3333333e-3f + z * (-1.9841270e-4f + z * 2.7557319e-6f))); }
static float c_ser(float x) { float z = x * x; return 1.0f - 0.5f * z + z * z * (4.1666667e-2f + z * (-1.3888889e-3f + z * 2.4801587e-5f)); }
float sinf(float x) { int32_t q; float r = quarter(x, &q), v = q & 1 ? c_ser(r) : s_ser(r); return q & 2 ? -v : v; }
float cosf(float x) { int32_t q; float r = quarter(x, &q), v = q & 1 ? s_ser(r) : c_ser(r); return (q + 1) & 2 ? -v : v; }
float tanf(float x) { int32_t q; float r = quarter(x, &q), s = s_ser(r), c = c_ser(r); return q & 1 ? -c / s : s / c; }
float atanf(float x)
{
    float a = fabsf(x), base = 0.0f, z, r;
    if (a > 2.4142136f) { base = 1.5707963f; a = -1.0f / a; }
    else if (a > 0.41421356f) { base = 0.78539816f; a = (a - 1.0f) / (a + 1.0f); }
    z = a * a;
    r = a + a * z * (-3.3333333e-1f + z * (0.2f + z * (-1.4285714e-1f + z * (1.1111111e-1f + z * (-9.0909091e-2f + z * (7.6923077e-2f + z * (-6.6666667e-2f + z * 4.2e-2f)))))));
    r += base;
    return x < 0.0f ? -r : r;
}
float atan2f(float y, float x)
{
    float a;
    if (x == 0.0f) return y > 0.0f ? 1.5707963f : y < 0.0f ? -1.5707963f : 0.0f;
    a = atanf(y / x);
    return x > 0.0f ? a : y < 0.0f ? a - 3.1415927f : a + 3.1415927f;
}
float asinf(float x) { return x >= 1.0f ? 1.5707963f : x <= -1.0f ? -1.5707963f : atan2f(x, sqrtf((1.0f - x) * (1.0f + x))); }
float acosf(float x) { return 1.5707963f - asinf(x); }
float expf(float x)                         /* 2^n and the series of what is left (at most ln 2 / 2) */
{
    float n, r; fbits b;
    if (x > 88.0f) return 1.6516363e38f;
    if (x < -87.0f) return 0.0f;
    n = floorf(x * 1.4426950f + 0.5f);
    r = x - n * 0.693359375f; r += n * 2.12194440e-4f;
    b.i = ((int32_t)n + 127) << 23;
    return b.f * (1.0f + r * (1.0f + r * (0.5f + r * (1.6666667e-1f + r * (4.1666667e-2f + r * (8.3333333e-3f + r * (1.3888889e-3f + r * 1.9841270e-4f)))))));
}
float exp2f(float x)
{
    float n = floorf(x + 0.5f), r = (x - n) * 0.69314718f; fbits b;
    if (x > 126.0f) return 8.5070592e37f;
    if (x < -125.0f) return 0.0f;
    b.i = ((int32_t)n + 127) << 23;
    return b.f * (1.0f + r * (1.0f + r * (0.5f + r * (1.6666667e-1f + r * (4.1666667e-2f + r * (8.3333333e-3f + r * (1.3888889e-3f + r * 1.9841270e-4f)))))));
}
static float log_split(float x, float *e)   /* x = 2^e m, m about 1; ln m */
{
    fbits b; float s, z; int32_t n;
    b.f = x; n = (int32_t)(b.u >> 23) - 127;
    b.u = (b.u & 0x7FFFFFu) | 0x3F800000u;
    if (b.f > 1.4142136f) { b.f *= 0.5f; n++; }
    s = (b.f - 1.0f) / (b.f + 1.0f); z = s * s;
    *e = (float)n;
    return 2.0f * s + 2.0f * s * z * (3.3333333e-1f + z * (0.2f + z * (1.4285714e-1f + z * 1.1111111e-1f)));
}
float logf(float x) { float e, m; if (!(x > 0.0f)) return -87.0f; m = log_split(x, &e); return m - e * 2.12194440e-4f + e * 0.693359375f; }
float log2f(float x) { float e, m; if (!(x > 0.0f)) return -126.0f; m = log_split(x, &e); return m * 1.4426950f + e; }
float log10f(float x) { return log2f(x) * 0.30103000f; }
float powf(float x, float y) { return y == 0.0f ? 1.0f : x > 0.0f ? exp2f(y * log2f(x)) : 0.0f; }
float cbrtf(float x) { float a = fabsf(x), y; if (!(a > 0.0f)) return 0.0f; y = exp2f(log2f(a) * 0.33333333f); y -= (y - a / (y * y)) * 0.33333333f; return x < 0.0f ? -y : y; }
float sinhf(float x) { float e; if (fabsf(x) < 0.5f) { float z = x * x; return x * (1.0f + z * (1.6666667e-1f + z * (8.3333333e-3f + z * 1.9841270e-4f))); } e = expf(x); return 0.5f * (e - 1.0f / e); }
float coshf(float x) { float e = expf(fabsf(x)); return 0.5f * (e + 1.0f / e); }
float tanhf(float x) { float e; if (fabsf(x) > 9.0f) return x > 0.0f ? 1.0f : -1.0f; if (fabsf(x) < 0.5f) return sinhf(x) / coshf(x); e = expf(2.0f * x); return (e - 1.0f) / (e + 1.0f); }
#ifndef MATHS_CHECK
/* a float to a 64-bit whole number: the compiler asks for it by this name (music.c, tank.c) */
long long __fixsfdi(float x)
{
    fbits b; int32_t e; long long m;
    b.f = x; e = (int32_t)((b.u >> 23) & 0xFFu) - 150;
    m = (long long)((b.u & 0x7FFFFFu) | 0x800000u);
    if (e < -23) return 0;
    m = e < 0 ? m >> -e : e < 39 ? m << e : 0x7FFFFFFFFFFFFFFFLL;
    return b.u >> 31 ? -m : m;
}
float __floatundisf(unsigned long long x) { return (float)(uint32_t)(x >> 32) * 4294967296.0f + (float)(uint32_t)x; }
float __floatdisf(long long x)              /* and back */
{
    unsigned long long a = x < 0 ? 0ull - (unsigned long long)x : (unsigned long long)x;
    float f = (float)(uint32_t)(a >> 32) * 4294967296.0f + (float)(uint32_t)a;
    return x < 0 ? -f : f;
}
#endif
#endif
