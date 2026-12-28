/* The body of sing.h, included once, by tank.c (so no build script needs a new file). */
static const double SH_ANGLES[7] = {0.0, -0.33, 0.33, -0.66, 0.66, -1.0, 1.0};
static const double SH_ANGLES5[5] = {0.0, -0.5, 0.5, -1.0, 1.0};   /* the FM-1 (the guard on): five looks, not seven */

static double sing_rem(double d, double m) { double r = fmod(d, m); return r < 0.0 ? r + m : r; }
static double sing_at(const sh_scale *sc, int d) { int n = sc->n; return (double)sc->cents[((d % n) + n) % n]; }
static int sing_fifth(const sh_scale *sc) { int b = 0; double bd = 1e9;
  for (int i = 0; i < sc->n; i++) { double d = fabs((double)sc->cents[i] - 700.0); if (d < bd) { bd = d; b = i; } } return b; }
int sh_sing_tones(const sh_scale *sc, int root, double out[5]) {
  int n = sc->n;
  if (n > 12) {
    if (((root % n) + n) % n == 0) { int h[3], k = sh_home_chord(sc, h); for (int i = 0; i < k; i++) out[i] = sing_at(sc, h[i]); return k; }
    out[0] = sing_at(sc, root); out[1] = sing_at(sc, root + sing_fifth(sc)); return 2;
  }
  for (int i = 0; i < 3; i++) out[i] = sing_at(sc, root + 2 * i);
  return 3;
}
void sh_sing_thirds(const sh_scale *sc, int *t3, int *t5) {
  if (sc->n <= 12) { *t3 = 2; *t5 = 4; return; }
  int f = sing_fifth(sc), h[3], k = sh_home_chord(sc, h), t = f;
  for (int i = 0; i < k; i++) if (h[i] != 0 && h[i] != f) { t = h[i]; break; }
  *t3 = t; *t5 = f;
}
/* the scales whose narrow steps are the colour, not a clash (the web's harm 'drone'), and the whole tunings */
static int sing_narrow(const sh_scale *sc) {
  static const char *const N[9] = {"hirajoshi", "inSen", "iwato", "bhairav", "maqamBayati", "maqamSaba", "slendro", "pelog", "overtone"};
  if (sc->n > 12) return 1;
  for (int i = 0; i < 9; i++) { const char *a = N[i], *b = sc->id; while (*a && *a == *b) { a++; b++; } if (*a == *b) return 1; }
  return 0;
}
static double sing_fold(double d) { d = sing_rem(d, 1200.0); return fmin2(d, 1200.0 - d); }
static double sing_mv(double d) { d = sing_fold(d); return d < 20.0 ? 1.3 : d <= 250.0 ? 0.0 : d <= 450.0 ? 0.2 : 0.55; }
static double sing_rub(double d, int drone) { d = sing_fold(d); return ((d > 40.0 && d <= 130.0) || d >= 560.0) ? (drone ? 0.75 : 1.5) : 0.0; }

static void sing_init(sh_sing *s) {
  s->on = 1; s->has_last = s->has_loud = 0; s->now_n = s->next_n = 0; s->drone = 0; s->mem_n = 0; s->bars = 0.0; s->bar_t = 0.0; s->leans = 0; s->widest = 0.0;
  for (int i = 0; i < SH_SMEM; i++) { s->mem_b[i] = -1e9; s->mem_c[i] = 0.0; }
}
static void sing_beat(const sh_sing *s, double t, double bpm, double *abs_b, double *at) {
  double b = (t - s->bar_t) * bpm / 60000.0; *abs_b = s->bars * 4.0 + b; *at = b; }

/* how badly a note at c cents sounding at t would sit in the line; ot, oc: the notes the other balls are about to ring */
static double sing_cost(const sh_sing *s, double c, double t, double bpm, const double *ot, const double *oc, int k) {
  int hp = s->has_last, mine = 1, hq = 0; double pt = hp ? s->last.t : 0.0, pc = hp ? s->last.c : 0.0, qt = 0.0, qc = 0.0, cost = 0.0;
  for (int i = 0; i < k; i++) {
    if (ot[i] <= t) { if (!hp || ot[i] > pt) { hp = 1; pt = ot[i]; pc = oc[i]; mine = 0; } }
    else if (!hq || ot[i] < qt) { hq = 1; qt = ot[i]; qc = oc[i]; }
    if (fabs(ot[i] - t) < 250.0) cost += sing_rub(oc[i] - c, s->drone);
  }
  if (hp) {
    if (mine && t - pt < 250.0) cost += sing_rub(pc - c, s->drone);
    double w = t - pt > 2500.0 ? 0.4 : 1.0;
    if (s->has_loud && mine && s->loud.t != pt) cost += (sing_mv(c - pc) * 0.4 + sing_mv(c - s->loud.c) * 0.8) * w;
    else cost += sing_mv(c - pc) * w;
  }
  if (hq) cost += sing_mv(qc - c) * 0.5;
  double ab, at; sing_beat(s, t, bpm, &ab, &at);
  int nx = at >= 4.0 - 1e-6 && s->next_n > 0, n = nx ? s->next_n : s->now_n, in = 0; const double *set = nx ? s->next_c : s->now_c;
  for (int i = 0; i < n; i++) if (sing_fold(set[i] - c) < 25.0) in = 1;
  if (n > 0 && !in) {   /* outside the chord: wrong on the bar's strong beats, fine in passing between them */
    double kk = round(at), d = hp ? sing_fold(c - pc) : 1e9; int on = fabs(at - kk) < 0.13, step = d <= 250.0 && d > 20.0;
    cost += on ? (sing_rem(kk, 2.0) < 0.5 ? 1.15 : 0.8) : step ? 0.15 : 0.45;
  }
  double back = ab - 8.0;
  for (int i = 0; i < SH_SMEM; i++) if (fabs(s->mem_b[i] - back) < 0.2 && sing_fold(s->mem_c[i] - c) < 60.0) { cost -= 0.35; break; }
  return cost;
}

/* the wall's own note in the octave nearest the line, inside the range the walls span */
static double sing_octave(const sh_sing *s, double c, double t, int octs, int pane, double r0, double r1) {
  if (!s->has_loud && !s->has_last) return c;
  const sh_snote *p = s->has_loud ? &s->loud : &s->last;
  if (!(t - p->t <= 6000.0)) return c;
  double span = 1200.0 * (double)octs, top = span + (pane ? 600.0 : 0.0);
  if (pane && c >= span && r0 < 0.3) return c;   /* now and then the front glass keeps its high sparkle */
  double dull = p->run > 0 ? 3000.0 : r1 < 0.4 ? 1500.0 : 0.0, best = c, bv = 1e9;
  for (int o = -2; o <= 2; o++) {
    double q = c + 1200.0 * (double)o; if (q < -20.0 || q > top) continue;
    double v = fabs(q - p->c) + fabs(q - span * 0.5) * 0.25 + (fabs(q - p->c) < 20.0 ? dull : 0.0);
    if (v < bv) { bv = v; best = q; }
  }
  return best;
}

static void sing_heard(sh_sing *s, double c, double t, double bpm, int sang) {
  sh_snote n = { t, c, s->has_last && fabs(s->last.c - c) < 20.0 ? s->last.run + 1u : 0u };
  s->last = n; s->has_last = 1;
  if (sang || !s->has_loud || t - s->loud.t > 4000.0) {
    double ab, at; sing_beat(s, t, bpm, &ab, &at);
    s->loud = n; s->has_loud = 1; s->mem_b[s->mem_n % SH_SMEM] = ab; s->mem_c[s->mem_n % SH_SMEM] = c; s->mem_n++;
  }
}
