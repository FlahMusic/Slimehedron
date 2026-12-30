/* Slimehedron for the FM-1: THE TANK SINGS, the ear that turns bounces into a line ((c) 2026 FlahMusic, all rights reserved). Included by tank.c.
 * Mirrors vst/slimehedron-core/src/tank/sing.rs line for line (ADR 0022): every wall keeps its own note; a bounce may
 * lean a few degrees toward whichever wall in reach sings best next, rings it in the octave nearest the line, and a note
 * that fits the line is louder than one that does not. No malloc. */
#ifndef SH_SING_H
#define SH_SING_H
#include "music.h"

#define SH_LEAN 0.21                 /* the most a bounce ever turns off its mirror angle (radians, 12 degrees) */
#define SH_SMEM 40
typedef struct { double t, c; uint32_t run; } sh_snote;
typedef struct {
  int on, has_last, has_loud; sh_snote last, loud;
  int drone;                                           /* a scale whose narrow steps are its colour (or a whole tuning) */
  double now_c[5], next_c[5]; int now_n, next_n;       /* the chord now and after the bar line: pitch classes, cents */
  double mem_b[SH_SMEM], mem_c[SH_SMEM]; uint32_t mem_n;
  double bars, bar_t;
  uint32_t leans; double widest;                       /* for tests */
} sh_sing;

int  sh_sing_tones(const sh_scale *sc, int root, double out[5]);
void sh_sing_thirds(const sh_scale *sc, int *t3, int *t5);
#endif
