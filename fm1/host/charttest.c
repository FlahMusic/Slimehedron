/* Host test of the chords that follow the scale (core/band.c: sh_band_chord_of, the charts, sh_band_cm_grow).
 *   1. every chart in every 7-note scale on the semitones: every chord tone is one of the scale's notes (the blues'
 *      dominant 7ths aside: their b7 is the blues)
 *   2. a scale change keeps the degrees and the chords are the new scale's at once (0 tones outside after the change)
 *   3. a 4-chord chart stretched to 8: 8 chords, no two neighbours the same, each move one of the table's
 *   4. the scale's own charts come first (dorian: a dorian chart; phrygian: a phrygian one; major: pop)
 *   5. no chart is named after a song (the old list had "kiss from a rose", "autumn leaves")
 *   6. every scale (all 52) gives every chart a chord on every slot (no crash, roots in 0..11)
 * make charts; prints PASS/FAIL, exit 1 on a fail. */
#include <stdio.h>
#include <string.h>
#include <math.h>
#include "../core/band.h"

static int fails = 0;
static void ok(int c, const char *m) { printf("  %s  %s\n", c ? "PASS" : "FAIL", m); if (!c) fails++; }
static const char *IDS[] = {"major", "minor", "dorian", "phrygian", "lydian", "mixolydian", "locrian", "harmMin", "melMin", "harmMaj", "hijaz", "bhairav", "hungarianMin", "lydianDom", "altered", "dorianSharp4", "lydianAug", "locrianNat2", "neapMin", "neapMaj", "persian", "enigmatic", "prometheus", "bebopDom", "wholeTone", "dimHW", "dimWH", "augmented", "pentaMaj", "pentaMin", "blues", "bluesMaj", "egyptian", "hirajoshi", "inSen", "iwato", "kumoi", "yo", "ryukyu", "chromatic", "maqamRast", "maqamBayati", "maqamSaba", "slendro", "pelog", "neutral7", "justMaj", "overtone", "edo19", "edo19all", "edo24", "edo31"};
#define NIDS ((int)(sizeof IDS / sizeof IDS[0]))

static int pcs_of(const sh_scale *sc, int pcs[12]) {   /* 1 = 7 notes, all on the semitones */
  memset(pcs, 0, 12 * sizeof(int));
  int on = sc->n == 7;
  for (int i = 0; i < sc->n; i++) { double c = sc->cents[i]; int r = (int)lround(c / 100.0); if (fabs(c - r * 100.0) > 15.0) on = 0; pcs[((r % 12) + 12) % 12]++; }
  for (int i = 0; i < 12; i++) if (pcs[i] > 1) on = 0;
  return on;
}
static int outside(const sh_band *b, const int pcs[12], int skip_dom) {
  int bad = 0;
  for (int i = 0; i < b->cm_n; i++) {
    if (skip_dom && b->cm_col[i] == SH_COL_DOM7) continue;
    for (int k = 0; k < 5 && SH_CQ_IV[b->cm_qual[i]][k] != 255; k++) if (!pcs[(b->cm_root[i] + SH_CQ_IV[b->cm_qual[i]][k]) % 12]) bad++;
  }
  return bad;
}

int main(void) {
  sh_band B; char m[300];
  int bad = 0, tried = 0, exotic = 0, exbad = 0;
  for (int s = 0; s < NIDS; s++) {
    const sh_scale *sc = sh_scale_by_id(IDS[s]); int pcs[12];
    if (!sc || !pcs_of(sc, pcs)) continue;
    int plain = 1;   /* does every degree stack a plain triad (a fifth on every degree)? */
    for (int d = 0; d < 7; d++) { int r = 0, q = sh_band_chord_of(sc, d, SH_COL_TRIAD, &r), o = 0;
      for (int k = 0; k < 5 && SH_CQ_IV[q][k] != 255; k++) if (!pcs[(r + SH_CQ_IV[q][k]) % 12]) o++;
      if (o) plain = 0; }
    if (!plain) exotic++;
    for (int c = 0; c < SH_NCHART; c++) for (int col = 0; col < SH_NCOL; col++) {
      memset(&B, 0, sizeof B); sh_band_cm_chart(&B, c, sc, 1);
      for (int i = 0; i < B.cm_n; i++) B.cm_col[i] = (uint8_t)col;
      sh_band_cm_derive(&B, sc);
      int o = outside(&B, pcs, 1);
      if (plain) { tried++; bad += o; } else exbad += o;
    }
  }
  snprintf(m, sizeof m, "1. every chart x every colour in every 7-note scale whose degrees all stack a plain chord: %d chord tones outside the scale (%d progressions; %d exotic scales, where a degree has no fifth, %d off-scale fifths there)", bad, tried, exotic, exbad);
  ok(bad == 0 && tried > 1000, m);

  {   /* 2. major -> dorian -> phrygian, the same progression */
    const char *seq[3] = {"major", "dorian", "phrygian"}; int out = 0, degs_same = 1; int8_t d0[SH_CM_MAX];
    memset(&B, 0, sizeof B); sh_band_cm_chart(&B, 5, sh_scale_by_id("major"), 1); memcpy(d0, B.cm_deg, sizeof d0);
    for (int k = 0; k < 3; k++) { const sh_scale *sc = sh_scale_by_id(seq[k]); int pcs[12]; pcs_of(sc, pcs);
      sh_band_cm_derive(&B, sc); out += outside(&B, pcs, 1); if (memcmp(d0, B.cm_deg, sizeof d0)) degs_same = 0; }
    snprintf(m, sizeof m, "2. major -> dorian -> phrygian: the degrees kept (%s), %d tones outside the new scale", degs_same ? "yes" : "no", out);
    ok(out == 0 && degs_same, m);
  }
  {   /* 3. grow */
    static const int8_t NX[7][4] = { {3, 4, 5, 1}, {4, 6, 3, -1}, {5, 3, -1, -1}, {4, 0, 1, -1}, {0, 5, -1, -1}, {3, 1, 4, -1}, {0, 2, -1, -1} };
    int okc = 1, rep = 0, n8 = 1;
    for (int s = 0; s < 7; s++) for (int c = 0; c < SH_NCHART; c++) {
      const sh_scale *sc = sh_scale_by_id(IDS[s]);
      memset(&B, 0, sizeof B); sh_band_cm_chart(&B, c, sc, 1);
      if (B.cm_n >= 8) continue;
      int was = B.cm_n; sh_band_cm_grow(&B, 8, sc);
      if (B.cm_n != 8) n8 = 0;
      for (int i = was; i < 8; i++) {
        int p = B.cm_deg[i - 1], q = B.cm_deg[i], in = 0;
        if (p == q) rep++;
        for (int k = 0; k < 4; k++) if (NX[p][k] == q) in = 1;
        if (!in) okc = 0;
      }
    }
    snprintf(m, sizeof m, "3. every short chart grown to 8 in the 7 modes: 8 chords (%s), %d repeats, every move from the table (%s)", n8 ? "yes" : "no", rep, okc ? "yes" : "no");
    ok(n8 && rep == 0 && okc, m);
    memset(&B, 0, sizeof B); sh_band_cm_chart(&B, 0, sh_scale_by_id("dorian"), 1); sh_band_cm_grow(&B, 8, sh_scale_by_id("dorian"));
    printf("     (pop in dorian, grown: degrees");
    for (int i = 0; i < 8; i++) printf(" %d%s", B.cm_deg[i] + 1, SH_CQ_NAME[B.cm_qual[i]]);
    printf(")\n");
  }
  {   /* 4. the scale's own charts first */
    int a = sh_band_chart_for(sh_scale_by_id("dorian"), 0), b = sh_band_chart_for(sh_scale_by_id("phrygian"), 0), c = sh_band_chart_for(sh_scale_by_id("major"), 0);
    snprintf(m, sizeof m, "4. the scale's own charts first: dorian -> \"%s\", phrygian -> \"%s\", major -> \"%s\"", SH_CHART[a].name, SH_CHART[b].name, SH_CHART[c].name);
    ok((SH_CHART[a].suits & 2) && (SH_CHART[b].suits & 4) && (SH_CHART[c].suits & 1), m);
  }
  {   /* 5. no song names */
    static const char *SONGS[] = {"kiss", "rose", "autumn", "leaves", "royal", "coltrane", "montgomery", "canon", "pachelbel", "let it", "stand by"};
    int hit = 0;
    for (int c = 0; c < SH_NCHART; c++) for (unsigned k = 0; k < sizeof SONGS / sizeof SONGS[0]; k++) if (strstr(SH_CHART[c].name, SONGS[k])) hit++;
    snprintf(m, sizeof m, "5. no chart is named after a song (%d hits)", hit); ok(hit == 0, m);
  }
  {   /* 6. every scale */
    int badr = 0, n = 0;
    for (int s = 0; s < NIDS; s++) { const sh_scale *sc = sh_scale_by_id(IDS[s]); if (!sc) { badr++; continue; }
      for (int c = 0; c < SH_NCHART; c++) { memset(&B, 0, sizeof B); sh_band_cm_chart(&B, c, sc, 1); sh_band_cm_grow(&B, 8, sc);
        for (int i = 0; i < 8; i++) { n++; if (B.cm_root[i] < 0 || B.cm_root[i] > 11 || B.cm_qual[i] >= SH_NCQ) badr++; } } }
    snprintf(m, sizeof m, "6. all %d scales x every chart: %d chords, %d broken", NIDS, n, badr); ok(badr == 0, m);
  }
  printf(fails ? "FAILED: %d\n" : "the chords follow the scale\n", fails);
  return fails ? 1 : 0;
}
