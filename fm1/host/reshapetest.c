/* Host test of the FM-1's live reshape (core/tank.c sh_tank_reshape; Flah 2026-12-14: "change shapes on fly too without
 * it resetting note data, it should flow smoothly and not jittery"). The FM-1's own tank (the guard, wall HP, popping
 * portals, auto notes), playing, then a new shape picked mid-song:
 *   1  the notes in the air are the same notes (their ids) the moment it is picked, and none is lost over the glide but
 *      the ones the tank always melts or drops
 *   2  no jump: at the moment it is picked the outline is the old one (every corner of each on the other's sides), at
 *      the hand-over too, and no corner moves more than SH_MORPH_STEP px a tick on the way
 *   3  it ends as exactly the new shape (its walls, its corners, its notes) within SH_MORPH_MS and a tick
 *   4  the notes go on: hits during the glide and after it, every note inside the walls the whole time
 *   5  picked again mid-glide (a fast knob): still no jump
 * Each with spin and without, to fewer walls and to more, a regular shape and a shard. Prints PASS/FAIL; exit 1 on a fail. */
#include <stdio.h>
#include <stdlib.h>
#include <math.h>
#include "../core/tank.h"

#define PI_ 3.14159265358979323846
#define SH_MORPH_STEP 24.0   /* px a tick: a 450 ms glide of a corner across the whole tank (600 px) is ~22 */
static sh_tank T; static int fails = 0;
static void ok(int c, const char *m) { printf("  %s  %s\n", c ? "PASS" : "FAIL", m); if (!c) fails++; }
static long tick = 0;
static int step1(void) { int n = sh_tank_tick(&T, tick * SH_FIXED, 100.0, 1); tick++; return n; }
static double seg_d(double px, double py, double ax, double ay, double bx, double by) {
  double ex = bx - ax, ey = by - ay, l2 = ex * ex + ey * ey, u = l2 > 0 ? ((px - ax) * ex + (py - ay) * ey) / l2 : 0;
  u = u < 0 ? 0 : u > 1 ? 1 : u; return hypot(px - ax - u * ex, py - ay - u * ey);
}
/* the farthest any corner of one outline is from the other's sides (0: the same outline) */
static double outline_gap(const double *ax, const double *ay, int an, const double *bx, const double *by, int bn) {
  double w = 0;
  for (int pass = 0; pass < 2; pass++) {
    const double *px = pass ? bx : ax, *py = pass ? by : ay, *qx = pass ? ax : bx, *qy = pass ? ay : by; int pn = pass ? bn : an, qn = pass ? an : bn;
    for (int i = 0; i < pn; i++) { double d = 1e9; for (int j = 0; j < qn; j++) { double e = seg_d(px[i], py[i], qx[j], qy[j], qx[(j + 1) % qn], qy[(j + 1) % qn]); if (e < d) d = e; } if (d > w) w = d; }
  }
  return w;
}
static void snap(double *x, double *y, int *n) { *n = T.n; for (int i = 0; i < T.n; i++) { x[i] = T.vx[i]; y[i] = T.vy[i]; } }
static int inside_all(void) { for (int i = 0; i < T.nb; i++) { const sh_ball *b = &T.balls[i]; if (b->warp || b->gone) continue;
  int open = 0; for (int w = 0; w < T.n; w++) if (T.walls[w].broken) open = 1;
  if (!open && !sh_tank_inside(&T, b->x, b->y)) return 0; } return 1; }

static void one(const char *name, int from, uint32_t from_sh, int to, uint32_t to_sh, double spin, int again) {
  char m[300];
  sh_tank_settings s = sh_tank_defaults();
  s.walls = from; s.shard = from_sh; s.spin = spin; s.guard = 1; s.wall_hp = 48; s.worm_pop = 1; s.worm_hold = 16; s.worm_max = 2;
  s.space = SH_SPACE_PORTAL; s.auto_notes = 1;
  sh_tank_init(&T, s, 11); sh_tank_start(&T, 0); tick = 0;
  for (int i = 0; i < 8; i++) sh_tank_add_ball(&T);
  for (int i = 0; i < 900; i++) { step1(); if (i % 240 == 0) sh_tank_on_bar(&T); }
  uint32_t ids[SH_BALLCAP]; int nb0 = T.nb; for (int i = 0; i < T.nb; i++) ids[i] = T.balls[i].id;
  double ox[SH_MAXWALLS], oy[SH_MAXWALLS], nx[SH_MAXWALLS], ny[SH_MAXWALLS]; int on, nn;
  uint32_t melted0 = T.melted, fell0 = T.fell;
  snap(ox, oy, &on);
  sh_tank_reshape(&T, to, to_sh, 0);
  snap(nx, ny, &nn);
  int same = T.nb == nb0; for (int i = 0; same && i < T.nb; i++) same = T.balls[i].id == ids[i];
  snprintf(m, sizeof m, "1  %s: the same %d notes the moment it is picked", name, nb0); ok(same && nb0 > 0, m);
  double g0 = outline_gap(ox, oy, on, nx, ny, nn);
  snprintf(m, sizeof m, "2  %s: no jump when picked (the outline %.3f px off the old)", name, g0); ok(g0 < 0.5, m);
  double worst = 0, hand = 0; int hits_in = 0, hits_after = 0, ticks = 0, inside = 1, done_at = -1;
  while (ticks < 120) {
    double px[SH_MAXWALLS], py[SH_MAXWALLS]; int pn; snap(px, py, &pn);
    int was = sh_tank_morphing(&T);
    if (again && ticks == 8) { sh_tank_reshape(&T, again, 0, 0); double qx[SH_MAXWALLS], qy[SH_MAXWALLS]; int qn; snap(qx, qy, &qn);
      double g = outline_gap(px, py, pn, qx, qy, qn); if (g > hand) hand = g; snap(px, py, &pn); }
    int h = step1(); ticks++;
    if (ticks % 240 == 0) sh_tank_on_bar(&T);
    double cx[SH_MAXWALLS], cy[SH_MAXWALLS]; int cn; snap(cx, cy, &cn);
    if (cn == pn) { for (int i = 0; i < cn; i++) { double d = hypot(cx[i] - px[i], cy[i] - py[i]) - fabs(spin) * 0.0003 * SH_TR * 1.01; if (d > worst) worst = d; } }
    else { double g = outline_gap(px, py, pn, cx, cy, cn) - fabs(spin) * 0.0003 * SH_TR * 1.01; if (g > hand) hand = g; }   /* the hand-over */
    if (was) hits_in += h; else hits_after += h;
    if (!inside_all()) inside = 0;
    if (was && !sh_tank_morphing(&T) && done_at < 0) done_at = ticks;
  }
  snprintf(m, sizeof m, "2  %s: smooth (a corner moves at most %.1f px a tick, the hand-over %.3f px)", name, worst, hand);
  ok(worst <= SH_MORPH_STEP && hand < 2.0, m);   /* (the hand-over tick still carries the glide's last ~0.6 px: a jump is tens) */
  int want = again ? again : to; uint32_t wsh = again ? 0 : to_sh;
  double ex[SH_MAXWALLS], ey[SH_MAXWALLS], c = cos(T.rot), sn = sin(T.rot), off = 0;
  for (int j = 0; j < want; j++) { double a = -PI_ / 2 + j * 2 * PI_ / want;
    if (wsh) { uint32_t h = wsh * 2654435761u + (uint32_t)j * 40503u; h ^= h >> 15; h *= 2246822519u; h ^= h >> 13; a += ((double)(h & 0xFFFFu) / 65535.0 - 0.5) * 0.7 * 2.0 * PI_ / want; }
    double px = SH_TR * cos(a), py = SH_TR * sin(a); ex[j] = SH_TCX + px * c - py * sn; ey[j] = SH_TCY + px * sn + py * c;
    double d = hypot(ex[j] - T.vx[j], ey[j] - T.vy[j]); if (d > off) off = d; }
  int glide_ms = done_at < 0 ? 99999 : (int)(done_at * SH_FIXED);
  snprintf(m, sizeof m, "3  %s: ends as the new shape (%d walls, corners %.4f px off) in %d ms", name, T.n, off, glide_ms);
  ok(T.n == want && T.s.walls == want && off < 1e-6 && done_at > 0 && glide_ms <= (again ? 450 + 8 * 17 : 450) + 17, m);
  int lost = 0; for (int i = 0; i < nb0; i++) { int here = 0; for (int k = 0; k < T.nb; k++) if (T.balls[k].id == ids[i]) here = 1; if (!here) lost++; }
  int fair = (int)(T.melted - melted0 + T.fell - fell0);
  snprintf(m, sizeof m, "1  %s: no note lost to the glide (%d of %d gone, %d melted or fell as always)", name, lost, nb0, fair);
  ok(lost <= fair, m);
  snprintf(m, sizeof m, "4  %s: the notes go on (%d hits gliding, %d after), all inside the walls", name, hits_in, hits_after);
  ok(hits_in > 0 && hits_after > 0 && inside, m);
}

int main(void) {
  one("hexagon -> triangle", 6, 0, 3, 0, 0, 0);
  one("triangle -> octagon", 3, 0, 8, 0, 0, 0);
  one("hexagon -> pentagon, spinning", 6, 0, 5, 0, 40, 0);
  one("square -> shard 6, spinning", 4, 0, 6, 3 * 7919u + 7, -60, 0);
  one("shard 7 -> square", 7, 4 * 7919u + 9, 4, 0, 0, 0);
  one("dodecagon -> heptagon -> decagon (a fast knob)", 12, 0, 7, 0, 30, 10);
  one("square -> heptagon -> triangle (a fast knob)", 4, 0, 7, 0, 0, 3);
  printf(fails ? "FAIL (%d)\n" : "PASS\n", fails);
  return fails ? 1 : 0;
}
