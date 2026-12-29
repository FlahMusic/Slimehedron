/* the WILD build's bent shapes (tank.c corner_base, ADR 0025): every setting of corners, squash, point and lean is a convex outline that
 * stays on the screen, and notes keep bouncing inside the odd ones.
 *   cc -O2 -std=c99 -DSL_WILD=1 -DSH_GOO_NONE -o wildtest fm1/host/wildtest.c -lm && ./wildtest */
#include <stdio.h>
#include "../core/tank.c"
#include "../core/music.c"
#include "../core/melody.c"
#include "../core/goo.c"
int main(void) {
  int bad = 0, n, a, b, c, shapes = 0; double far = 0, thin = 1e9;
  for (n = 3; n <= 12; n++) for (a = 1; a < 32; a += 3) for (b = 1; b < 32; b += 3) for (c = 1; c < 32; c += 3) {
    double x[16], y[16], s = 0; int i;
    for (i = 0; i < n; i++) { corner_base(n, 0x80000000u | (uint32_t)a | (uint32_t)b << 5 | (uint32_t)c << 10, i, &x[i], &y[i]); if (hypot(x[i], y[i]) > far) far = hypot(x[i], y[i]); }
    for (i = 0; i < n; i++) { int j = (i + 1) % n, k = (i + 2) % n; double q = (x[j] - x[i]) * (y[k] - y[j]) - (y[j] - y[i]) * (x[k] - x[j]); if (q <= 1.0) bad++; s += x[i] * y[j] - x[j] * y[i]; }
    if (s / 2 < thin) thin = s / 2;
    shapes++; }
  printf("%s  %d shapes, %d corners not convex; furthest corner %.0f (a plain one %.0f); smallest %.0f px2\n", bad || far > SH_TR * 1.02 ? "FAIL" : "PASS", shapes, bad, far, (double)SH_TR, thin);
  static const uint32_t K[8][4] = {{3, 0, 0, 0}, {5, 0, 0, 0}, {3, 1, 1, 31}, {3, 31, 31, 1}, {5, 31, 1, 31}, {8, 1, 31, 31}, {12, 31, 31, 31}, {12, 1, 1, 1}};
  for (int q = 0; q < 8; q++) { sh_tank_settings s = sh_tank_defaults(); static sh_tank t; long out = 0, hits = 0; s.walls = (int)K[q][0]; s.shard = !K[q][1] ? 0u : 0x80000000u | K[q][1] | K[q][2] << 5 | K[q][3] << 10; s.guard = 1; s.auto_notes = 1;
    sh_tank_init(&t, s, 7); sh_tank_start(&t, 0.0);
    for (int i = 0; i < 60 * 120; i++) { hits += sh_tank_tick(&t, (double)i * 1000.0 / 60.0, 110.0, 1); for (int w = 0; w < t.nb; w++) if (!t.balls[w].warp && !t.balls[w].gone && !sh_tank_inside(&t, SH_TCX + (t.balls[w].x - SH_TCX) * 0.9, SH_TCY + (t.balls[w].y - SH_TCY) * 0.9)) out++; }
    int ok = hits > 60 && out < 600; bad += !ok;
    printf("%s  %u corners (%u %u %u): %ld hits in 2 min, %ld ball-ticks outside\n", ok ? "PASS" : "FAIL", K[q][0], K[q][1], K[q][2], K[q][3], hits, out); }
  return bad != 0;
}
