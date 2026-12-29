/* The banded normal-space tank renderer. See drawtank.h. */
#include <math.h>
#include "drawtank.h"
#include "paint.h"

#define MID (SH_SCREEN / 2.0f)
/* where the tank sits and how big (st_set_frame): the middle of the screen at ST_K, or lifted and smaller over a page's
 * panel */
static float g_cx = MID, g_cy = MID, g_k = ST_K, g_cam = ST_CAM;
void st_set_frame(float cx, float cy, float k) { g_cx = cx; g_cy = cy; g_k = k; }
void st_set_cam(float cam) { g_cam = cam > 300.0f ? cam : 300.0f; }
void (*st_bg_row)(uint16_t *row, int y, int xlo, int xhi);   /* the page under the tank (0: a plain colour) */

void st_tumble(float a, float b, float M[9]) {   /* the web's _M = Ry(a) * Rx(b) */
  float ca = cosf(a), sa = sinf(a), cb = cosf(b), sb = sinf(b);
  M[0] = ca; M[1] = sa * sb; M[2] = sa * cb;
  M[3] = 0;  M[4] = cb;      M[5] = -sb;
  M[6] = -sa; M[7] = ca * sb; M[8] = ca * cb;
}
void st_tumble3(float a, float b, float c, float M[9]) {   /* Rz(c) * Ry(a) * Rx(b): the tumble, then the view rolled (the
                                                            * horizon tips; a roll on the box's side is only its spin) */
  float T[9], cc = cosf(c), sc = sinf(c);
  st_tumble(a, b, T);
  for (int j = 0; j < 3; j++) { M[j] = cc * T[j] - sc * T[3 + j]; M[3 + j] = sc * T[j] + cc * T[3 + j]; M[6 + j] = T[6 + j]; }
}

/* the web's P3: box-local (x, y in tank px; z 0 the front glass .. 1 the back) to the screen; *s = the scale there */
static void p3(const float M[9], double x, double y, double z, float *sx, float *sy, float *s) {
  float cx = (float)(x - SH_TCX), cy = (float)(y - SH_TCY), cz = (float)(z * SH_TBOXD - SH_TBOXD / 2.0);
  float wx = M[0] * cx + M[1] * cy + M[2] * cz, wy = M[3] * cx + M[4] * cy + M[5] * cz, wz = M[6] * cx + M[7] * cy + M[8] * cz + (float)(SH_TBOXD / 2.0);
  float f = g_cam / (g_cam + wz);
  *sx = g_cx + wx * f * g_k; *sy = g_cy + wy * f * g_k; *s = f * g_k;
}

/* a polygon's edges (the horizontal ones never cross a row centre: left out) */
static void poly_make(st_poly *p, const float *x, const float *y, int n, uint16_t col, float alpha) {
  p->n = 0; p->ylo = 1e9f; p->yhi = -1e9f; p->col = col; p->k = (uint8_t)k32(alpha);
  for (int i = 0; i < n && p->n < ST_PMAX; i++) { int j = (i + 1) % n; float x0 = x[i], y0 = y[i], x1 = x[j], y1 = y[j];
    if (y0 == y1) continue;
    if (y0 > y1) { float q = x0; x0 = x1; x1 = q; q = y0; y0 = y1; y1 = q; }
    st_edge *e = &p->e[p->n++]; e->y0 = y0; e->y1 = y1; e->x0 = x0; e->sl = (x1 - x0) / (y1 - y0);
    if (y0 < p->ylo) p->ylo = y0;
    if (y1 > p->yhi) p->yhi = y1; }
}
/* a line w px wide, its constants for seg_row */
static void seg_make(st_seg *s, float ax, float ay, float bx, float by, float w, uint16_t col, float alpha) {
  float dx = bx - ax, dy = by - ay, L2 = dx * dx + dy * dy, wi = w - 1.0f; if (L2 < 1e-6f) L2 = 1e-6f;
  s->ax = ax; s->ay = ay; s->dx = dx; s->dy = dy; s->iL2 = 1.0f / L2; s->idy = (dy > 1e-3f || dy < -1e-3f) ? 1.0f / dy : 0.0f;
  { float iL = 1.0f / sqrtf(L2); s->nx = dy * iL; s->ny = -dx * iL; }
  s->ylo = (ay < by ? ay : by) - w; s->yhi = (ay < by ? by : ay) + w;
  s->w = w; s->w2 = w * w; s->wi2 = wi > 0.0f ? wi * wi : -1.0f; s->alpha = alpha; s->col = col; s->k = (uint8_t)k32(alpha);
}

void st_view_prepare(st_view *v, const sh_tank *t, const float M[9], float hue0, const float *ballHue) {
  int td = t->s.scale->n * t->s.octs; float s;
  v->n = t->n; v->pymin = 1e9f; v->pymax = -1e9f; v->liq_on = v->pour_on = 0;
  for (int i = 0; i < t->n; i++) {
    const sh_wall *e = &t->walls[i];
    p3(M, e->ax, e->ay, 0.0, &v->fx[i], &v->fy[i], &s);
    p3(M, e->ax, e->ay, 1.0, &v->bx[i], &v->by[i], &s);
    float lo = v->fy[i] < v->by[i] ? v->fy[i] : v->by[i], hi = v->fy[i] < v->by[i] ? v->by[i] : v->fy[i];
    if (lo < v->pymin) v->pymin = lo;
    if (hi > v->pymax) v->pymax = hi;
    float lit = (float)e->flash * 1.4f; v->lit[i] = lit > 1 ? 1 : lit;   /* a struck wall glows, then fades */
    v->open[i] = e->broken && !(e->reform > 0);                          /* an open gap is not drawn */
    {   /* wall HP (Flah 2026-11-25: "as it takes damage have it slowly fade in color and intensity until it breaks"): whole,
         * full strength; each hit takes a step of its colour (to 65% on its last) and its strength (to 70%). At 20% and a quarter
         * of its colour, a few notes left the whole tank as hairlines within seconds (fm1-emu 2026-11-30: the "too
         * translucent" of 11-25 back again); drawtanktest's worn walls: the faintest rim keeps 59% of a whole wall's
         * contrast (the old fade: 18%). A healing wall comes back from nothing */
      float f = 1.0f, c = 1.0f;
      if (t->s.wall_hp) { int full = sh_tank_wall_hp_full(t);
        c = e->broken ? (float)e->reform : (float)(e->hp - 1) / (float)(full > 1 ? full - 1 : 1);
        f = e->broken ? (float)e->reform : 0.7f + 0.3f * c; }
      v->hpf[i] = f < 0.0f ? 0.0f : f > 1.0f ? 1.0f : f; v->hpc[i] = c < 0.0f ? 0.0f : c > 1.0f ? 1.0f : c; }
    /* each wall a solid pastel of its own note (Flah 2026-11-25: "too translucent and hard to see ... against the background":
     * the colour was 0.38 saturated): 0.55, struck 0.8, and its colour drains with its HP */
    v->wc[i] = pastel(hue0 + (td > 0 ? (float)e->deg / (float)td : 0), (0.55f + 0.25f * v->lit[i]) * (0.65f + 0.35f * v->hpc[i]), 0.97f);
  }
  for (int i = 0; i < t->n; i++) { int j = (i + 1) % t->n; float a = v->fy[i], b = v->fy[j], c = v->by[i], d = v->by[j];
    float lo = a < b ? a : b, hi = a < b ? b : a; lo = c < lo ? c : lo; lo = d < lo ? d : lo; hi = c > hi ? c : hi; hi = d > hi ? d : hi;
    v->wy0[i] = lo - 1.0f; v->wy1[i] = hi + 1.0f; }
  for (int h = 0; h < SH_NWORM; h++) {   /* a wormhole: a disc in its wall's plane, across the wall and front to back */
    const sh_worm *P = &t->worm[h]; v->hn[h] = 0;
    if (!t->worm_on || h >= t->worm_n || P->rad < SH_BR) continue;
    for (int k = 0; k < ST_HOLE; k++) { float a = 6.2831853f * (float)k / ST_HOLE, c = cosf(a) * (float)P->rad, sn = sinf(a) * (float)P->rad;
      p3(M, SH_TCX + P->x + P->t1[0] * c, SH_TCY + P->y + P->t1[1] * c, (P->z + sn) / SH_TBOXD + 0.5, &v->hx[h][k], &v->hy[h][k], &s); }
    v->hy0[h] = 1e9f; v->hy1[h] = -1e9f;
    for (int k = 0; k < ST_HOLE; k++) { if (v->hy[h][k] < v->hy0[h]) v->hy0[h] = v->hy[h][k]; if (v->hy[h][k] > v->hy1[h]) v->hy1[h] = v->hy[h][k]; }
    v->hy0[h] -= 2.0f; v->hy1[h] += 2.0f;
    v->hn[h] = ST_HOLE; }
  v->hrim[0] = rgb565(255 / 255.0f, 156 / 255.0f, 207 / 255.0f); v->hdeep[0] = rgb565(122 / 255.0f, 69 / 255.0f, 200 / 255.0f);   /* the web's WORMC */
  v->hrim[1] = rgb565(134 / 255.0f, 232 / 255.0f, 214 / 255.0f); v->hdeep[1] = rgb565(47 / 255.0f, 116 / 255.0f, 196 / 255.0f);
  v->hrim[2] = rgb565(255 / 255.0f, 214 / 255.0f, 120 / 255.0f); v->hdeep[2] = rgb565(176 / 255.0f, 96 / 255.0f, 40 / 255.0f);    /* (the FM-1's other two) */
  v->hrim[3] = rgb565(196 / 255.0f, 170 / 255.0f, 255 / 255.0f); v->hdeep[3] = rgb565(84 / 255.0f, 60 / 255.0f, 170 / 255.0f);
  v->nb = 0;
  for (int bi = 0; bi < t->nb; bi++) {
    const sh_ball *b = &t->balls[bi];
    if (b->warp) continue;   /* in the other dimension: not drawn */
    int i = v->nb++;
    p3(M, b->x, b->y, b->z, &v->x[i], &v->y[i], &s);
    v->r[i] = (float)SH_BR * s * 1.5f; v->z[i] = (float)b->z;            /* a touch bigger than the web's: 240 px */
    p3(M, b->x, b->y, 1.0, &v->sx[i], &v->sy[i], &s);                    /* its shadow on the back pane */
    v->sx[i] += 3.0f * g_k; v->sy[i] += 5.0f * g_k; v->sr[i] = (float)SH_BR * s * 1.05f;
    v->bc[i] = pastel(ballHue ? ballHue[b - t->balls] : hue0 + 0.618f * (float)(b - t->balls), 0.6f, 0.98f);
    int k = i; while (k > 0 && v->z[v->order[k - 1]] < v->z[i]) { v->order[k] = v->order[k - 1]; k--; }   /* far first */
    v->order[k] = i;
  }
  v->nd = 0;
  for (int k = 0; k < t->goo.n && v->nd < SH_GOO_MAXD; k++) {
    const sh_drop *p = &t->goo.d[k];
    p3(M, p->x, p->y, p->z, &v->dx[v->nd], &v->dy[v->nd], &s);
    v->dr[v->nd] = (float)p->r * s * (p->pooled ? 1.0f : 0.7f); v->dpool[v->nd] = p->pooled; v->nd++;
  }
  v->goo = pastel(0.42f, 0.42f, 0.86f);    /* mint, a shade darker than the page (look question 6) */
  /* THE CAPS (Flah 2026-12-01: the 'agon' shapes "seem like they are missing the front and back walls ... it needs
   * illusion of colored walls like all other walls"): the back face a coloured glass like a wall's (0.42), the front face
   * a light tint over everything but its rim (0.18), so a pentagon reads as a solid prism as the triangle does. It was a
   * faint lilac back pane (0.25 of a near-white) and no front at all */
  v->pane = pastel(hue0 + 0.5f, 0.5f, 0.94f);
  /* once a frame: the polygons' edges and the lines' constants (st_seg, st_poly) */
  poly_make(&v->back, v->bx, v->by, v->n, v->pane, 0.42f);
  poly_make(&v->front, v->fx, v->fy, v->n, pastel(hue0 + 0.08f, 0.4f, 0.98f), 0.18f);
  v->nside = 0;
  for (int i = 0; i < v->n; i++) { int j = (i + 1) % v->n;
    float qx[4] = { v->fx[i], v->fx[j], v->bx[j], v->bx[i] }, qy[4] = { v->fy[i], v->fy[j], v->by[j], v->by[i] };
    if (v->open[i]) { v->side[i].n = 0; v->side[i].ylo = 1e9f; v->side[i].yhi = -1e9f; continue; }
    poly_make(&v->side[i], qx, qy, 4, v->wc[i], (0.42f + 0.25f * v->lit[i]) * v->hpf[i]); }   /* (the glass: 0.16 was hard to see) */
  v->nside = v->n;
  for (int h = 0; h < SH_NWORM; h++) {   /* a hole: its rim (the outline grown 1.3 px), then its inside (shrunk 1.3 px) */
    v->hole[h][0].n = v->hole[h][1].n = 0; v->hole[h][0].ylo = v->hole[h][1].ylo = 1e9f; v->hole[h][0].yhi = v->hole[h][1].yhi = -1e9f;
    if (!v->hn[h]) continue;
    float cx = 0, cy = 0, rs = 0, ox[ST_HOLE], oy[ST_HOLE], ix[ST_HOLE], iy[ST_HOLE];
    for (int k = 0; k < ST_HOLE; k++) { cx += v->hx[h][k]; cy += v->hy[h][k]; }
    cx /= ST_HOLE; cy /= ST_HOLE;
    for (int k = 0; k < ST_HOLE; k++) rs += sqrtf((v->hx[h][k] - cx) * (v->hx[h][k] - cx) + (v->hy[h][k] - cy) * (v->hy[h][k] - cy));
    rs = rs / ST_HOLE; if (rs < 2.0f) rs = 2.0f;
    for (int k = 0; k < ST_HOLE; k++) { float go = 1.0f + 1.3f / rs, gi = 1.0f - 1.3f / rs;
      ox[k] = cx + (v->hx[h][k] - cx) * go; oy[k] = cy + (v->hy[h][k] - cy) * go;
      ix[k] = cx + (v->hx[h][k] - cx) * gi; iy[k] = cy + (v->hy[h][k] - cy) * gi; }
    poly_make(&v->hole[h][0], ox, oy, ST_HOLE, v->hrim[h], 0.9f);
    poly_make(&v->hole[h][1], ix, iy, ST_HOLE, v->hdeep[h], 0.85f);
  }
  v->nunder = v->nover = 0;
  for (int i = 0; i < v->n; i++) seg_make(&v->under[v->nunder++], v->fx[i], v->fy[i], v->bx[i], v->by[i], 1.0f, 0xFFFF, 0.55f);   /* rails */
  for (int i = 0; i < v->n; i++) { int j = (i + 1) % v->n; if (v->open[i]) continue;
    seg_make(&v->under[v->nunder++], v->bx[i], v->by[i], v->bx[j], v->by[j], 1.3f, v->wc[i], 0.85f * v->hpf[i]);           /* back edges */
    seg_make(&v->over[v->nover++], v->fx[i], v->fy[i], v->fx[j], v->fy[j], 1.7f, v->wc[i], 0.95f * v->hpf[i]); }             /* the front rim */
}

/* a polygon's inside on row yc, columns xlo..xhi, even-odd */
static void poly_row(const st_poly *p, float yc, uint16_t *row, int xlo, int xhi) {
  if (yc < p->ylo || yc >= p->yhi) return;
  float xs[ST_PMAX]; int nx = 0;
  for (int i = 0; i < p->n; i++) { const st_edge *e = &p->e[i]; if (yc >= e->y0 && yc < e->y1) xs[nx++] = e->x0 + (yc - e->y0) * e->sl; }
  for (int a = 1; a < nx; a++) { float kk = xs[a]; int b = a - 1; while (b >= 0 && xs[b] > kk) { xs[b + 1] = xs[b]; b--; } xs[b + 1] = kk; }
  for (int a = 0; a + 1 < nx; a += 2) { int x0 = (int)ceilf(xs[a] - 0.5f), x1 = (int)floorf(xs[a + 1] - 0.5f);
    x0 = x0 < xlo ? xlo : x0; x1 = x1 > xhi ? xhi : x1;
    for (int px = x0; px <= x1; px++) row[px] = blend565(row[px], p->col, p->k); }
}
/* the pixels on row yc within w of a line, columns xlo..xhi, the last pixel feathered (paint.h's paint_seg_row, its
 * constants from st_seg) */
static void seg_row(const st_seg *s, float yc, uint16_t *row, int xlo, int xhi) {
  if (yc < s->ylo || yc > s->yhi) return;
  float tl = 0.0f, th = 1.0f;
  if (s->idy != 0.0f) { float t0 = (yc - s->w - s->ay) * s->idy, t1 = (yc + s->w - s->ay) * s->idy; if (t0 > t1) { float q = t0; t0 = t1; t1 = q; }
    tl = t0 > 0.0f ? t0 : 0.0f; th = t1 < 1.0f ? t1 : 1.0f; if (tl > th) return; }
  float xa = s->ax + s->dx * tl, xb = s->ax + s->dx * th, lo = xa < xb ? xa : xb, hi = xa < xb ? xb : xa;
  int x0 = (int)(lo - s->w), x1 = (int)(hi + s->w) + 1;
  x0 = x0 < xlo ? xlo : x0; x1 = x1 > xhi ? xhi : x1;
  /* the distance to the line is linear along the row: one add a pixel (the stretch past an end is at most w: a line is
   * 1..1.4 px wide; the projection with its clamp and square root cost a seventh of a busy frame, fm1-emu 2026-11-18) */
  float v = ((float)x0 + 0.5f - s->ax) * s->nx + (yc - s->ay) * s->ny;
  for (int px = x0; px <= x1; px++, v += s->nx) { float d = v < 0.0f ? -v : v;
    if (d < s->w) row[px] = blend565(row[px], s->col, d < s->w - 1.0f ? s->k : k32(s->alpha * (s->w - d))); }
}

/* a disc's pixels on one row, columns xlo..xhi: the body paints each pixel px (ddx: its offset from the centre) */
#define DISC_ROW(cx, cy, rad, yc, ...) do { float dy_ = (yc) - (cy), R_ = (rad); if (dy_ * dy_ < R_ * R_) { \
    float hw_ = sqrtf(R_ * R_ - dy_ * dy_); int x0_ = (int)ceilf((cx) - hw_ - 0.5f), x1_ = (int)floorf((cx) + hw_ - 0.5f); \
    x0_ = x0_ < xlo ? xlo : x0_; x1_ = x1_ > xhi ? xhi : x1_; \
    for (int px = x0_; px <= x1_; px++) { float ddx = px + 0.5f - (cx); (void)ddx; __VA_ARGS__ } } } while (0)

/* THE GOO AS ONE SLIME (Flah 2026-11-25: "it pretty much just looks like ... a bunch of balls together instead of an
 * actual cohesive slime type object ... the density and the circularness ... of each individual particle is just wrong").
 * Each drop was its own see-through disc: overlaps stacked darker and every drop kept its own round edge. Now a metaball
 * field: each drop adds (1 - d^2 / R^2)^2 out to R = GOO_REACH (1.6) x its radius, and one surface is drawn where the sum passes
 * GOO_T: neighbours flow into one body, the fill is even, the edge soft (anti-aliased over GOO_SOFT of the field) with a
 * darker rim, so it reads as one object. GOO_T is where a lone drop's surface falls on its own radius (1 - 1/REACH^2)^2,
 * so a single drop looks the size it did. Spray (drops not yet pooled, "the dot particles of slime that come off of the
 * notes") counts 0.45: alone it is a small bead (about a third of a drop's size), it shows whole only as it joins the
 * slime. Cost (fm1-emu, 40 keys over 20 s): worst 5 s window 36.2 fps against 41.0 with the discs (no square root a
 * row, only the columns the band's goo can reach cleared: 32.3 before those two). */
#define GOO_REACH 1.6f
#define GOO_T 0.371f             /* (1 - 1 / 1.6^2)^2 */
#define GOO_SOFT 0.22f
/* ---- THE LIQUID ---- */
float st_liquid_cap(const st_view *v, float *gx, float *gy) {
  /* the box on screen: its silhouette is the outline round its front and back corners (a convex prism) */
  float lo = v->pymin, hi = v->pymax, best = -1.0f; *gx = MID; *gy = hi;
  if (v->n < 3 || hi - lo < 4.0f) return 1.0f;
  for (int i = 0; i < v->n; i++) { int j = (i + 1) % v->n; if (!v->open[i]) continue;   /* an open wall: its lowest corner on screen */
    float xs[4] = {v->fx[i], v->fx[j], v->bx[i], v->bx[j]}, ys[4] = {v->fy[i], v->fy[j], v->by[i], v->by[j]};
    for (int k = 0; k < 4; k++) if (ys[k] > best) { best = ys[k]; *gx = xs[k]; *gy = ys[k]; } }
  if (best < 0.0f) return 1.0f;
  { float c = (hi - best) / (hi - lo); return c < 0.0f ? 0.0f : c > 1.0f ? 1.0f : c; }
}
void st_liquid(st_view *v, float level, float slosh, float phase, uint16_t col, float pour, float gx, float gy) {
  float px[2 * SH_MAXWALLS], py[2 * SH_MAXWALLS], hx[2 * SH_MAXWALLS + 2], hy[2 * SH_MAXWALLS + 2];
  int n = 0, h = 0;
  v->liq_on = 0; v->pour_on = 0;
  if (v->n < 3) return;
  for (int i = 0; i < v->n; i++) { px[n] = v->fx[i]; py[n++] = v->fy[i]; px[n] = v->bx[i]; py[n++] = v->by[i]; }
  for (int i = 1; i < n; i++) { float x = px[i], y = py[i]; int j = i - 1;   /* by x, then y (insertion: 32 points at most) */
    while (j >= 0 && (px[j] > x || (px[j] == x && py[j] > y))) { px[j + 1] = px[j]; py[j + 1] = py[j]; j--; }
    px[j + 1] = x; py[j + 1] = y; }
  for (int pass = 0; pass < 2; pass++) {   /* the hull: lower then upper chain (Andrew's monotone chain) */
    int base = h;
    for (int k = 0; k < n; k++) { int i = pass ? n - 1 - k : k;
      while (h >= base + 2 && (hx[h - 1] - hx[h - 2]) * (py[i] - hy[h - 2]) - (hy[h - 1] - hy[h - 2]) * (px[i] - hx[h - 2]) <= 0.0f) h--;
      hx[h] = px[i]; hy[h++] = py[i]; }
    h--; }
  if (h < 3) return;
  poly_make(&v->hull, hx, hy, h, col, 0.4f);
  float lo = v->hull.ylo, hi = v->hull.yhi, base = hi - (level < 0 ? 0 : level > 1 ? 1 : level) * (hi - lo), top = 1e9f;
  if (level > 0.004f) {
    int x0 = (int)hx[0], x1 = (int)hx[0];
    for (int i = 1; i < h; i++) { if ((int)hx[i] < x0) x0 = (int)hx[i]; if ((int)hx[i] > x1) x1 = (int)hx[i]; }
    if (x0 < 0) x0 = 0;
    if (x1 > SH_SCREEN - 1) x1 = SH_SCREEN - 1;
    float bot = -1e9f;
    {   /* two waves, the beat's slosh and a slow swell, stepped column to column by turning (a sine and a cosine each, no
         * sinf a column: 360 of them were a sixth of a frame's preparing on the chip) */
      const float c1 = 0.99639f, s1 = 0.08490f, c2 = 0.98200f, s2 = 0.18886f;   /* cos, sin of 0.085 and 0.19 rad */
      float a1 = (float)x0 * 0.085f + phase, a2 = (float)x0 * 0.19f - phase * 1.7f;
      float sa = sinf(a1), ca = cosf(a1), sb = sinf(a2), cb = cosf(a2), A2 = 0.45f * slosh;
      for (int x = x0; x <= x1; x++) {
        float y = base + slosh * sa + A2 * sb, t;
        v->surf[x] = (int16_t)(y * 16.0f);
        if (y < top) top = y;
        if (y > bot) bot = y;
        t = sa * c1 + ca * s1; ca = ca * c1 - sa * s1; sa = t;
        t = sb * c2 + cb * s2; cb = cb * c2 - sb * s2; sb = t; } }
    v->liq_bot = bot;
    for (int x = 0; x < x0; x++) v->surf[x] = 32767;
    for (int x = x1 + 1; x < SH_SCREEN; x++) v->surf[x] = 32767;
    v->liq_top = top; v->liq_on = top < hi;
  }
  v->liq = col; v->liq_rim = blend565(col, 0xFFFF, 14u);
  if (pour > 0.2f && gy < SH_SCREEN) { v->pour_on = 1; v->pour_x = gx; v->pour_y = gy; v->pour_w = pour; v->pour_t = phase; }
}
#define LIQ_RIM  26u   /* the surface's bright line (of 32) */
/* the liquid under it: exactly half (2026-12-15). A 50/50 blend in RGB565 needs no multiply: each channel's low bit
 * masked off (0xF7DE), both halved and added (the old "MMX alpha blending" trick); the liquid's half worked out once */
#define LIQ_HALF(p, h) ((uint16_t)((((p) & 0xF7DEu) >> 1) + (h)))
/* blend565 with b's share (expanded, times k) worked out once: ik = 32 - k */
static inline uint16_t blend_pre(uint16_t a, uint32_t Bk, uint32_t ik) {
  uint32_t A = (a | ((uint32_t)a << 16)) & 0x07E0F81Fu, r = ((Bk + A * ik) >> 5) & 0x07E0F81Fu;
  return (uint16_t)(r | (r >> 16));
}
/* the front glass and the liquid behind it in ONE pass (the liquid blended on its own cost a fifth of the frame rate in
 * fm1-emu with a full tank, 33.3 -> 26.8 fps: 2026-12-14): under the surface a pixel takes the liquid's colour instead of
 * the front cap's light tint, one blend either way; only the side glass showing past the front cap costs a blend more */
static void front_liq_row(const st_view *v, float yc, uint16_t *row, int xlo, int xhi) {
  if (!v->liq_on || yc < v->liq_top || yc >= v->hull.yhi) { poly_row(&v->front, yc, row, xlo, xhi); return; }
  float hl = 1e9f, hr = -1e9f, fl = 1e9f, fr = -1e9f;
  for (int i = 0; i < v->hull.n; i++) { const st_edge *e = &v->hull.e[i]; if (yc < e->y0 || yc >= e->y1) continue;
    float x = e->x0 + (yc - e->y0) * e->sl; if (x < hl) hl = x; if (x > hr) hr = x; }
  if (yc >= v->front.ylo && yc < v->front.yhi)
    for (int i = 0; i < v->front.n; i++) { const st_edge *e = &v->front.e[i]; if (yc < e->y0 || yc >= e->y1) continue;
      float x = e->x0 + (yc - e->y0) * e->sl; if (x < fl) fl = x; if (x > fr) fr = x; }
  int a = (int)ceilf(hl - 0.5f) + 1, b = (int)floorf(hr - 0.5f) - 1;   /* (the liquid: a pixel in from the glass) */
  int fa = (int)ceilf(fl - 0.5f), fb = (int)floorf(fr - 0.5f);        /* (the front cap, as poly_row fills it) */
  int lo = a < fa ? a : fa, hi = b > fb ? b : fb, y16 = (int)(yc * 16.0f);
  uint16_t fc = v->front.col, lh = (uint16_t)((v->liq & 0xF7DEu) >> 1), rim = v->liq_rim; uint32_t fk = v->front.k;
#ifdef SL_WILD
  { int d = (int)((yc - v->liq_top) * 0.125f); lh = (uint16_t)((v->jelly[d < 0 ? 0 : d > 31 ? 31 : d] & 0xF7DEu) >> 1); }   /* (a row's own depth: no blend a pixel more) */
#endif
  if (lo < xlo) lo = xlo;
  if (hi > xhi) hi = xhi;
  if (yc >= v->liq_bot + 1.5f) {                           /* the whole row under the surface: straight runs, one blend a pixel with
                                                            * its colour's share worked out once */
    uint32_t Bf = ((uint32_t)(fc | ((uint32_t)fc << 16)) & 0x07E0F81Fu) * fk;
    int x = lo;
    for (; x <= hi && x < a; x++) if (x >= fa && x <= fb) row[x] = blend_pre(row[x], Bf, 32u - fk);
    for (; x <= hi && x <= b; x++) row[x] = LIQ_HALF(row[x], lh);
    for (; x <= hi; x++) if (x >= fa && x <= fb) row[x] = blend_pre(row[x], Bf, 32u - fk);
    return;
  }
  for (int x = lo; x <= hi; x++) {
    int d = (y16 - v->surf[x]) >> 3;                       /* half px under the surface */
    if (d >= 0 && x >= a && x <= b) row[x] = d < 3 ? blend565(row[x], rim, LIQ_RIM) : LIQ_HALF(row[x], lh);
    else if (x >= fa && x <= fb) row[x] = blend565(row[x], fc, fk);
  }
}
#ifdef SL_WILD
void st_wild_wob(st_view *v, int wall, float amp) {
  int j = (wall + 1) % v->n, q = v->nwob++ * ST_WSEG; float ax = v->fx[wall], ay = v->fy[wall], dx = v->fx[j] - ax, dy = v->fy[j] - ay, L = sqrtf(dx * dx + dy * dy) + 0.01f;
  static const float BOW[ST_WSEG + 1] = {0.0f, 0.5f, 0.866f, 1.0f, 0.866f, 0.5f, 0.0f};
  if (amp > L * 0.12f) amp = L * 0.12f;
  if (amp < -L * 0.12f) amp = -L * 0.12f;
  float nx = -dy / L * amp, ny = dx / L * amp;
  for (int i = 0; i < ST_WSEG; i++) { float a = (float)i / ST_WSEG, b = (float)(i + 1) / ST_WSEG;
    seg_make(&v->wob[q + i], ax + dx * a + nx * BOW[i], ay + dy * a + ny * BOW[i], ax + dx * b + nx * BOW[i + 1], ay + dy * b + ny * BOW[i + 1], 2.0f, blend565(v->wc[wall], 0xFFFF, 14u), 0.95f); }
}
void st_wild_jelly(st_view *v, float hue) {
  for (int i = 0; i < 32; i++) { float d = (float)i / 18.0f; if (d > 1.0f) d = 1.0f;   /* bright and thin on top, deep below, a soap turn of hue */
    v->jelly[i] = pastel(hue + 0.035f * sinf(d * 5.0f), 0.48f + 0.30f * d, 0.98f - 0.24f * d); }
  v->liq = v->jelly[6]; v->liq_rim = blend565(v->jelly[0], 0xFFFF, 20u);
}
/* the jelly's own marks on a row the liquid has filled: a light edge down both sides, a gloss across its shoulder */
static void jelly_row(const st_view *v, float yc, uint16_t *row, int xlo, int xhi) {
  if (!v->liq_on || yc < v->liq_top || yc >= v->hull.yhi) return;
  float hl = 1e9f, hr = -1e9f; int y16 = (int)(yc * 16.0f);
  for (int i = 0; i < v->hull.n; i++) { const st_edge *e = &v->hull.e[i]; if (yc < e->y0 || yc >= e->y1) continue;
    float x = e->x0 + (yc - e->y0) * e->sl; if (x < hl) hl = x; if (x > hr) hr = x; }
  int a = (int)ceilf(hl - 0.5f) + 1, b = (int)floorf(hr - 0.5f) - 1; static const uint8_t K[4] = {16, 11, 6, 3};
  for (int i = 0; i < 4 && a + i < b - i; i++) { int l = a + i, r = b - i;
    if (l >= xlo && l <= xhi && y16 > v->surf[l]) row[l] = blend565(row[l], v->liq_rim, K[i]);
    if (r >= xlo && r <= xhi && y16 > v->surf[r]) row[r] = blend565(row[r], v->liq_rim, K[i]); }
  float d = yc - v->liq_bot - 9.0f, w = hr - hl;            /* the gloss: a flat oval under the surface, up on the left */
  if (w > 40.0f && d > -4.0f && d < 4.0f) { float hw = w * 0.15f * sqrtf(1.0f - d * d / 16.0f), cx = hl + w * 0.3f; int g0 = (int)(cx - hw), g1 = (int)(cx + hw);
    if (g0 < xlo) g0 = xlo;
    if (g1 > xhi) g1 = xhi;
    for (int x = g0; x <= g1; x++) row[x] = blend565(row[x], 0xFFFF, d < 2.0f && d > -2.0f ? 15u : 8u); }
}
static void spark_row(const st_view *v, int y, uint16_t *row, int xlo, int xhi) {
  for (int i = 0; i < v->nspark; i++) { int d = y - v->spy[i]; if (d < 0 || d > 1) continue;
    for (int x = v->spx[i]; x <= v->spx[i] + 1; x++) if (x >= xlo && x <= xhi) row[x] = blend565(row[x], v->spc[i], v->spk[i]); }
}
#endif
static void pour_row(const st_view *v, float yc, uint16_t *row, int xlo, int xhi) {
  if (!v->pour_on || yc < v->pour_y) return;
  float fall = yc - v->pour_y, w = v->pour_w * (1.0f + 0.5f / (1.0f + fall * 0.05f)), cx = v->pour_x + 0.9f * sinf(fall * 0.16f - v->pour_t * 3.0f);
  int a = (int)(cx - w), b = (int)(cx + w);
  if (a < xlo) a = xlo;
  if (b > xhi) b = xhi;
  for (int x = a; x <= b; x++) row[x] = blend565(row[x], (float)x + 0.5f < cx - w * 0.3f ? v->liq_rim : v->liq, 22u);
}
void st_draw_band(const st_view *v, int y0, int rows, uint16_t *buf, uint16_t bg, int xlo, int xhi) {
  static int dl[SH_GOO_MAXD]; int nd = 0;   /* the drops whose field reaches this band (and these columns) */
  static float acc[SH_SCREEN];
  if (xlo < 0) xlo = 0;
  if (xhi > SH_SCREEN - 1) xhi = SH_SCREEN - 1;
  int bx0 = xhi + 1, bx1 = xlo - 1;          /* the columns the band's goo can touch: only those are cleared and read */
  for (int k = 0; k < v->nd; k++) { float R = v->dr[k] * GOO_REACH;
    if (v->dy[k] + R >= (float)y0 && v->dy[k] - R <= (float)(y0 + rows) && v->dx[k] + R >= (float)xlo && v->dx[k] - R <= (float)(xhi + 1)) {
      int a = (int)(v->dx[k] - R), b = (int)(v->dx[k] + R) + 1;
      if (a < bx0) bx0 = a;
      if (b > bx1) bx1 = b;
      dl[nd++] = k; } }
  if (bx0 < xlo) bx0 = xlo;
  if (bx1 > xhi) bx1 = xhi;
  const uint16_t shade = rgb565(0.24f, 0.14f, 0.43f), white = 0xFFFF;
  const uint16_t rim = blend565(v->goo, shade, 12u);   /* the slime's edge: its own colour, deeper */
  for (int r = 0; r < rows; r++) {
    uint16_t *row = buf + r * SH_SCREEN; float yc = (float)(y0 + r) + 0.5f;
    if (st_bg_row) st_bg_row(row, y0 + r, xlo, xhi); else for (int x = xlo; x <= xhi; x++) row[x] = bg;
    if (yc < v->pymin - 3 || yc > v->pymax + 3) { pour_row(v, yc, row, xlo, xhi); continue; }   /* nothing of the box on this row (a
                                                                  * stream pouring out falls past it) */
    poly_row(&v->back, yc, row, xlo, xhi);                                                               /* the back pane */
    for (int i = 0; i < v->nb; i++) DISC_ROW(v->sx[i], v->sy[i], v->sr[i], yc, row[px] = blend565(row[px], shade, 5u););
    for (int i = 0; i < v->nside; i++) poly_row(&v->side[i], yc, row, xlo, xhi);                         /* the side walls, glass */
    for (int i = 0; i < v->nunder; i++) seg_row(&v->under[i], yc, row, xlo, xhi);                        /* rails, back edges */
    for (int h = 0; h < SH_NWORM; h++) if (v->hn[h]) { poly_row(&v->hole[h][0], yc, row, xlo, xhi); poly_row(&v->hole[h][1], yc, row, xlo, xhi); }   /* wormholes */
    if (nd) {                                                                                           /* the goo: one surface */
      int gx0 = xhi + 1, gx1 = xlo - 1;
      for (int px = bx0; px <= bx1; px++) acc[px] = 0.0f;
      for (int q = 0; q < nd; q++) { int k = dl[q]; float R = v->dr[k] * GOO_REACH, ir2 = 1.0f / (R * R), w = v->dpool[k] ? 1.0f : 0.45f;
        float dy = yc - v->dy[k]; if (dy * dy >= R * R) continue;
        int a = (int)ceilf(v->dx[k] - R - 0.5f), b = (int)floorf(v->dx[k] + R - 0.5f);   /* (the box: no square root; the field ends itself) */
        if (a < xlo) a = xlo;
        if (b > xhi) b = xhi;
        if (a > b) continue;
        if (a < gx0) gx0 = a;
        if (b > gx1) gx1 = b;
        { float dx = (float)a + 0.5f - v->dx[k], base = 1.0f - dy * dy * ir2;     /* (the distance stepped, not remade) */
          for (int px = a; px <= b; px++, dx += 1.0f) { float q2 = base - dx * dx * ir2; if (q2 > 0.0f) acc[px] += q2 * q2 * w; } } }
      for (int px = gx0; px <= gx1; px++) { float f = acc[px] - GOO_T; if (f <= 0.0f) continue;
        float e = f / GOO_SOFT;                                       /* 0 at the surface .. 1 a little inside it */
        uint16_t col = e < 1.0f ? blend565(rim, v->goo, k32(e)) : v->goo;
        if (f > GOO_SOFT * 2.0f) { float g = (f - GOO_SOFT * 2.0f) * 0.35f; col = blend565(col, white, k32(g > 0.25f ? 0.25f : g)); }   /* a sheen where it is thick */
        row[px] = blend565(row[px], col, k32(e < 1.0f ? 0.35f + 0.55f * e : 0.9f)); } }
#ifdef SL_WILD
    for (int i = 0; i < v->ntail; i++) DISC_ROW(v->tlx[i], v->tly[i], v->tlr[i], yc, row[px] = blend565(row[px], v->tlc[i], v->tlk[i]););
#endif
    for (int o = 0; o < v->nb; o++) { int i = v->order[o]; float R = v->r[i]; uint32_t kz = k32(1.0f - 0.3f * v->z[i]);   /* balls, far first */
      float il = 0.55f / (R * R * 1.6f), hy = (yc - v->y[i]) + R * 0.4f, hy2 = hy * hy;
      DISC_ROW(v->x[i], v->y[i], R, yc, { float hx = ddx + R * 0.35f, l = 0.55f - (hx * hx + hy2) * il;
        row[px] = blend565(row[px], l > 0 ? blend565(v->bc[i], white, k32(l)) : v->bc[i], kz); }); }
    front_liq_row(v, yc, row, xlo, xhi);                                         /* the front cap, a light tint (and the FM-1's liquid) */
    pour_row(v, yc, row, xlo, xhi);
#ifdef SL_WILD
    jelly_row(v, yc, row, xlo, xhi);
#endif
    for (int i = 0; i < v->nover; i++) seg_row(&v->over[i], yc, row, xlo, xhi);                          /* the front rim on top */
#ifdef SL_WILD
    for (int i = 0; i < v->nwob * ST_WSEG; i++) seg_row(&v->wob[i], yc, row, xlo, xhi);
    spark_row(v, y0 + r, row, xlo, xhi);
#endif
  }
}
