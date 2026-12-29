/* THE WILD BUILD'S LIFE ON THE SCREEN (-DSL_WILD=1; ADR 0025): the plugin's 2026-12-28 window at 240 px. Included by
 * slime_ui.c only. The normal build never sees this file. Everything is worked out once a frame; a row only reads it.
 *   - the liquid's surface is water: 61 points, each pulled by its neighbours; a note going through it or a wall struck
 *     near it pushes it, and the ripple runs along
 *   - its colour glides to the chord's (the plugin's rate), it does not jump
 *   - a struck wall throws sparks off and shakes like a string; each ball draws a short tail
 *   - four of the minis are the band: each hops to its own part and fades when that part is off; the fifth keeps the beat */
#ifndef SLIME_WILD_H
#define SLIME_WILD_H
#define SW_N 61
static float sw_h[SW_N], sw_v[SW_N], sw_hue = -1.0f;
typedef struct { float x, y, vx, vy; int16_t ms; uint16_t c; } sw_spark;
static sw_spark sw_sp[ST_NSPARK];
static float sw_lit[SH_MAXWALLS];
static uint32_t sw_hit_at[SH_MAXWALLS], sw_hits, sw_rng = 0x1234567u;
typedef struct { uint32_t id; float x[ST_NTAIL], y[ST_NTAIL]; uint8_t under, n; } sw_tail;
static sw_tail sw_tl[SH_BALLCAP];
static float sw_rnd(void) { sw_rng = sw_rng * 1664525u + 1013904223u; return (float)(sw_rng >> 16) / 65536.0f; }
static void sw_push(float x, float v)       /* a push on the water at column x */
{
    int i = (int)(x * 0.25f), k;
    for (k = -1; k <= 1; k++) if (i + k >= 0 && i + k < SW_N) sw_v[i + k] += k ? v * 0.5f : v;
}
static float sw_glide(float want, float dt) /* the liquid's hue, the short way round the wheel */
{
    float d;
    want -= floorf(want);
    if (sw_hue < 0.0f) sw_hue = want;
    d = want - sw_hue; d -= floorf(d + 0.5f);
    sw_hue += d * (1.0f - expf(-dt * 3.5f)); sw_hue -= floorf(sw_hue);
    return sw_hue;
}
/* after st_liquid: the water, the hits, the sparks, the tails. ids: each drawn ball's id */
static void sw_frame(st_view *v, const uint32_t *ids, float dt, int on)
{
    int i, k, s;
    float a = dt * 60.0f; if (a > 3.0f) a = 3.0f;
    v->nspark = 0; v->ntail = 0; v->nwob = 0;
    if (!on) return;
    for (s = 0; s < 2; s++) {                              /* two steps a frame: steady at 30 fps */
        for (i = 0; i < SW_N; i++) {
            float l = sw_h[i ? i - 1 : 0], r = sw_h[i < SW_N - 1 ? i + 1 : i];
            sw_v[i] += ((l + r - 2.0f * sw_h[i]) * 0.22f - sw_h[i] * 0.012f) * a * 0.5f;
        }
        for (i = 0; i < SW_N; i++) { sw_v[i] *= 1.0f - 0.025f * a; sw_h[i] += sw_v[i] * a * 0.5f; if (sw_h[i] > 7.0f) sw_h[i] = 7.0f; if (sw_h[i] < -7.0f) sw_h[i] = -7.0f; }
    }
    for (i = 0; i < v->n; i++) {                           /* a wall just struck */
        float f = v->lit[i];
        if (f > sw_lit[i] + 0.25f && !v->open[i]) {
            int j = (i + 1) % v->n, b = -1; float mx = (v->fx[i] + v->fx[j]) * 0.5f, my = (v->fy[i] + v->fy[j]) * 0.5f, bd = 1e9f, dx, dy, L;
            for (k = 0; k < v->nb; k++) { dx = v->x[k] - mx; dy = v->y[k] - my; if (dx * dx + dy * dy < bd) { bd = dx * dx + dy * dy; b = k; } }
            if (b >= 0 && bd < 3600.0f) { mx = v->x[b]; my = v->y[b]; }
            dx = 120.0f - mx; dy = 110.0f - my; L = sqrtf(dx * dx + dy * dy) + 1.0f; dx /= L; dy /= L;
            for (s = 0, k = 0; k < ST_NSPARK && s < 6; k++) if (sw_sp[k].ms <= 0) {
                float q = 45.0f + 80.0f * sw_rnd(), w = (sw_rnd() - 0.5f) * 1.6f;
                sw_sp[k].x = mx; sw_sp[k].y = my; sw_sp[k].vx = (dx - dy * w) * q; sw_sp[k].vy = (dy + dx * w) * q;
                sw_sp[k].ms = (int16_t)(300.0f + 300.0f * sw_rnd()); sw_sp[k].c = sl_bl(v->wc[i], 0xFFFFu, 12u); s++;
            }
            sw_hit_at[i] = fm1_ms | 1u; sw_hits++;
            if (v->liq_on) sw_push(mx, 2.6f * (my > v->liq_top - 20.0f ? 1.0f : 0.4f));
        }
        sw_lit[i] = f;
        if (sw_hit_at[i] && !v->open[i] && v->nwob < ST_NWOB) {   /* it shakes: one bow of a string, dying in 0.7 s */
            float t = (float)(fm1_ms - sw_hit_at[i]) * 0.001f;
            if (t > 0.7f) sw_hit_at[i] = 0; else st_wild_wob(v, i, 5.0f * expf(-t * 5.0f) * sinf(t * (52.0f + 5.0f * (float)(i % 5))));
        }
    }
    for (k = 0; k < ST_NSPARK; k++) if (sw_sp[k].ms > 0) {
        sw_spark *p = &sw_sp[k];
        p->x += p->vx * dt; p->y += p->vy * dt; p->vy += 170.0f * dt; p->ms = (int16_t)(p->ms - (int)(dt * 1000.0f));
        if (p->ms > 0 && p->x > 1.0f && p->x < 238.0f && p->y > 1.0f && p->y < 238.0f) { s = v->nspark++; v->spx[s] = (int16_t)p->x; v->spy[s] = (int16_t)p->y; v->spc[s] = p->c; v->spk[s] = (uint8_t)(p->ms > 200 ? 30 : 4 + p->ms / 8); }
    }
    for (k = 0; k < v->nb; k++) {                          /* a ball's tail, and its splash as it goes through the surface */
        sw_tail *q = &sw_tl[k]; int x = (int)v->x[k], in;
        if (q->id != ids[k]) { int o; for (o = k + 1; o < SH_BALLCAP && sw_tl[o].id != ids[k]; o++) {}
            if (o < SH_BALLCAP) { sw_tail z = *q; *q = sw_tl[o]; sw_tl[o] = z; } else { q->id = ids[k]; q->n = 0; q->under = 2; } }
        in = v->liq_on && x >= 0 && x < 240 && v->y[k] * 16.0f > (float)v->surf[x];
        if (q->under != 2 && in != q->under) sw_push(v->x[k], in ? 2.2f : -1.8f);
        q->under = (uint8_t)in;
        if (q->n) { float dx = v->x[k] - q->x[0], dy = v->y[k] - q->y[0]; if (dx * dx + dy * dy > 1600.0f) q->n = 0; }
        for (i = 0; i < q->n; i++) { s = v->ntail++; v->tlx[s] = q->x[i]; v->tly[s] = q->y[i]; v->tlr[s] = v->r[k] * (0.78f - 0.2f * (float)i); v->tlc[s] = v->bc[k]; v->tlk[s] = (uint8_t)(13 - 4 * i); }
        for (i = ST_NTAIL - 1; i > 0; i--) { q->x[i] = q->x[i - 1]; q->y[i] = q->y[i - 1]; }
        q->x[0] = v->x[k]; q->y[0] = v->y[k]; if (q->n < ST_NTAIL) q->n++;
    }
    if (v->liq_on) for (i = 0; i < 240; i++) if (v->surf[i] != 32767) {   /* the water onto the surface */
        int c = i >> 2, f = i & 3; float y = sw_h[c] + (sw_h[c + 1 < SW_N ? c + 1 : c] - sw_h[c]) * 0.25f * (float)f, t;
        v->surf[i] = (int16_t)(v->surf[i] - (int)(y * 16.0f)); t = (float)v->surf[i] * 0.0625f;
        if (t < v->liq_top) v->liq_top = t;
        if (t > v->liq_bot) v->liq_bot = t;
    }
}
#endif
