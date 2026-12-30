/* SPDX-License-Identifier: LicenseRef-FlahMusic */
/* maths.c against the pc's own library. gcc -O2 -I. tests/maths-check.c -lm (from fm1/app) ; exits 1 on a miss */
#include <stdio.h>
#include <stdint.h>
#include <math.h>
#define N(f) f my_##f
#define MATHS_CHECK
#define floorf my_floorf
#define ceilf my_ceilf
#define truncf my_truncf
#define roundf my_roundf
#define lroundf my_lroundf
#define sqrtf my_sqrtf
#define hypotf my_hypotf
#define fmodf my_fmodf
#define nextafterf my_nextafterf
#define sinf my_sinf
#define cosf my_cosf
#define tanf my_tanf
#define atanf my_atanf
#define atan2f my_atan2f
#define asinf my_asinf
#define acosf my_acosf
#define expf my_expf
#define exp2f my_exp2f
#define logf my_logf
#define log2f my_log2f
#define log10f my_log10f
#define powf my_powf
#define cbrtf my_cbrtf
#define sinhf my_sinhf
#define coshf my_coshf
#define tanhf my_tanhf
#include "../maths.c"
static int bad;
static void one(const char *n, float (*f)(float), double (*g)(double), double lo, double hi, int rel, double tol)
{
    double w = 0, at = 0; int i;
    for (i = 0; i <= 200000; i++) {
        double x = lo + (hi - lo) * i / 200000.0; float xf = (float)x;
        double a = f(xf), b = g(xf), e = fabs(a - b) / (rel ? fmax(fabs(b), 1e-30) : 1.0);
        if (!(e <= w)) { w = e; at = x; }
    }
    if (!(w <= tol)) bad++;
    printf("%s %-7s worst %.2e at %.4f\n", w <= tol ? "ok  " : "FAIL", n, w, at);
}
static float a2(float t) { return my_atan2f((float)sin(t), (float)cos(t)); }
static double id(double t) { return atan2((float)sin(t), (float)cos(t)); }
static float md(float x) { return my_fmodf(x, 6.2831855f); }
static double mg(double x) { return fmod(x, 6.2831855f); }
static float pw(float x) { return my_powf(x, 1.7f); }
static double pg(double x) { return pow(x, 1.7f); }
int main(void)
{
    one("floor", my_floorf, floor, -9000.3, 9000.7, 0, 0); one("ceil", my_ceilf, ceil, -9000.3, 9000.7, 0, 0);
    one("round", my_roundf, round, -900.25, 900.7, 0, 0); one("sqrt", my_sqrtf, sqrt, 1e-6, 1e5, 1, 2e-7);
    one("sin", my_sinf, sin, -200, 200, 0, 4e-7); one("cos", my_cosf, cos, -200, 200, 0, 4e-7); one("tan", my_tanf, tan, -1.4, 1.4, 1, 6e-7);
    one("atan2", a2, id, -3.14, 3.14, 0, 5e-7); one("asin", my_asinf, asin, -1, 1, 0, 6e-7); one("acos", my_acosf, acos, -1, 1, 0, 7e-7);
    one("exp", my_expf, exp, -80, 80, 1, 4e-7); one("exp2", my_exp2f, exp2, -100, 100, 1, 3e-7); one("log", my_logf, log, 1e-4, 1000, 0, 1e-6);
    one("log2", my_log2f, log2, 1e-4, 1000, 0, 1.2e-6); one("pow", pw, pg, 0.001, 200, 1, 2e-6); one("cbrt", my_cbrtf, cbrt, -50, 50, 1, 3e-7);
    one("sinh", my_sinhf, sinh, -9, 9, 1, 8e-7); one("cosh", my_coshf, cosh, -9, 9, 1, 8e-7); one("tanh", my_tanhf, tanh, -12, 12, 1, 8e-7);
    one("fmod", md, mg, -400, 400, 0, 3e-5);
    return bad != 0;
}
