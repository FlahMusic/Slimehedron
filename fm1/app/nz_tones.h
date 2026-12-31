/* SPDX-License-Identifier: LicenseRef-noizyboi
 * A voice made of many sines (2026-12-30, ours). Tone 1 is the pitch, tone k its k-th harmonic; every tone has its own slow
 * wobble at its own speed, and the odd ones and the even ones come out apart, so they can sit left and right.
 * Tone 1, the bass, goes to both: it carries most of the weight, and in one ear it pulled the whole sound over by 10 dB.
 * No sine is worked out while it plays: each tone is a point going round a circle in small steps (s += e c, c -= e s: the
 * "magic circle", an old public recipe). Measured on the FM-1's code: 13 us a tone in a 5805 us block; a sine table 24, a short polynomial 43.
 * On its own but for nz_math.h: any of Flah's projects can use it. In chunks of TN_CHUNK samples. */
#ifndef NZ_TONES_H
#define NZ_TONES_H
#include "nz_math.h"
#ifndef NZ_HOT
#define NZ_HOT
#endif
#define TN_N 6                           /* tones a voice */
#define TN_CHUNK 16
typedef struct { float shape, bell, a[TN_N], m[TN_N]; } tn_look_t;   /* how loud each tone is, and at how many times the pitch */
typedef struct { float c[TN_N], s[TN_N], g[TN_N], r[TN_N], m[TN_N], w[TN_N], d[TN_N]; uint32_t turn; } tn_t;   /* d: how far the push has it down */
/* loudness and place of the tones: shape 0 .. 1 = the first alone .. all of them, bright; bell 0 .. 1 = harmonic .. a bell's.
 * The same loudness at any shape. Cheap when nothing moved */
void tn_look(tn_look_t *l, float shape, float bell);
void tn_start(tn_t *t, uint32_t seed);
/* the next TN_CHUNK samples into odd and even. one: how much of tone 1 each gets (0.707 when they sit hard left and right,
 * 0.5 when they sit in one place). f: the pitch in cycles a sample. bend: a pitch factor for each half of them (its mean there), or 0.
 * push: each tone's loudness from outside, 0 .. 1 (0 for none). wob 0 .. 1: how far the tones wobble (loudness and a few cents); rate: the middle wobble's speed in cycles a sample */
void tn_run(tn_t *t, const tn_look_t *l, const float *push, float f, const float *bend, float wob, float rate, float one, float *odd, float *even);
#endif
