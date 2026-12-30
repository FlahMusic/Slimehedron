/* SPDX-License-Identifier: LicenseRef-FlahMusic */
/* the FM-1's toolchain has no maths library we may ship: ours, single precision (../maths.c). Device only. */
#ifndef SL_MATH_H
#define SL_MATH_H
#include <stdint.h>
#define M_PI 3.14159265358979323846
#define INFINITY (__builtin_inff())
#define NAN (__builtin_nanf(""))
float sinf(float), cosf(float), tanf(float), atan2f(float, float), atanf(float), asinf(float), acosf(float);
float expf(float), exp2f(float), logf(float), log2f(float), log10f(float), powf(float, float), cbrtf(float);
float sinhf(float), coshf(float), tanhf(float), fmodf(float, float), hypotf(float, float), sqrtf(float), nextafterf(float, float);
float floorf(float), ceilf(float), roundf(float), truncf(float);
long lroundf(float);
static inline float fabsf(float x) { union { float f; uint32_t u; } b; b.f = x; b.u &= 0x7FFFFFFFu; return b.f; }
static inline float copysignf(float x, float y) { union { float f; uint32_t u; } a, b; a.f = x; b.f = y; a.u = (a.u & 0x7FFFFFFFu) | (b.u & 0x80000000u); return a.f; }
static inline float fminf(float a, float b) { return a < b ? a : b; }
static inline float fmaxf(float a, float b) { return a > b ? a : b; }
static inline int sl_finite(float x) { union { float f; uint32_t u; } b; b.f = x; return (b.u & 0x7F800000u) != 0x7F800000u; }
static inline int sl_nan(float x) { union { float f; uint32_t u; } b; b.f = x; return (b.u & 0x7FFFFFFFu) > 0x7F800000u; }
#define isfinite(x) sl_finite(x)
#define isnan(x) sl_nan(x)
#define lround(x) lroundf(x)
#endif
