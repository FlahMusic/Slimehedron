/* Prints fm1/core/band.c's plans for vst/slimehedron-core/src/band/band_golden.txt (the Rust port must print the same).
 * Build and run (WSL or any gcc): gcc -O1 -I fm1/core vst/tools/band-ref.c fm1/core/band.c fm1/core/music.c -lm -o /tmp/bandref && /tmp/bandref */
#include <stdio.h>
#include "band.h"
static void dump(sh_band *b, const sh_scale *sc, int bars, const char *tag) {
  sh_band_bar o;
  for (int i = 0; i < bars; i++) {
    sh_band_next_bar(b, sc, &o);
    printf("%s bar %d chord %d next %d fill %d key %d\n", tag, i, o.chord, o.next, o.fill, o.key_moved);
    for (int k = 0; k < o.nd; k++) printf(" D %d %d %d %d %.6f\n", o.drum[k].step, o.drum[k].note, o.drum[k].vel, o.drum[k].kind, o.drum[k].nudge);
    for (int k = 0; k < o.nb; k++) printf(" B %d %d %d %.4f %.6f %.6f\n", o.bass[k].step, o.bass[k].len, o.bass[k].vel, o.bass[k].cents, o.bass[k].nudge, o.bass[k].gate);
    for (int k = 0; k < o.nc; k++) printf(" C %d %d %d %.4f %.6f\n", o.comp[k].step, o.comp[k].len, o.comp[k].vel, o.comp[k].cents, o.comp[k].nudge);
  }
}
int main(void) {
  const char *scales[] = {"major", "minor", "dorian", "pentaMaj", "edo19all", "maqamRast"};
  for (int k = 0; k < sh_band_nkits(); k++) {
    for (int s = 0; s < 6; s++) {
      sh_band b; char tag[64];
      sh_band_init(&b, k, 12345u + 977u * (unsigned)k + 31u * (unsigned)s);
      b.journey = 24; b.step_ms = 150.0; b.bpm = 100.0; b.swmod = 0.6;
      snprintf(tag, sizeof tag, "%s/%s", sh_band_kit_name(k), scales[s]);
      dump(&b, sh_scale_by_id(scales[s]), 20, tag);
    }
    { sh_band b; sh_band_init(&b, k, 777u + (unsigned)k); b.human = 0; dump(&b, sh_scale_by_id("major"), 12, "robot"); }
    { sh_band b; sh_band_init(&b, k, 99u + (unsigned)k); sh_band_cm_chart(&b, sh_band_chart_for(sh_scale_by_id("minor"), k), sh_scale_by_id("minor"), 1); dump(&b, sh_scale_by_id("minor"), 16, "chart"); }
    { sh_band b; sh_band_init(&b, k, 5u + (unsigned)k); sh_band_cm_famous(&b, k * 3, k & 1, 2); dump(&b, sh_scale_by_id("major"), 16, "famous"); }
    { sh_band b; sh_band_init(&b, k, 55u + (unsigned)k); sh_band_cm_grow(&b, 5, sh_scale_by_id("dorian")); dump(&b, sh_scale_by_id("dorian"), 12, "grow"); }
    { sh_band b; sh_band_init(&b, k, 3u + (unsigned)k); sh_band_pat_from_kit(&b); b.pat_on = 1; b.pat[1] |= 0x0808u; dump(&b, sh_scale_by_id("major"), 8, "pattern"); }
    { sh_band b; sh_band_init(&b, k, 11u + (unsigned)k); uint8_t pcs[3] = {9, 0, 4}; b.hand_deg = sh_band_hand_root(sh_scale_by_id("major"), pcs, 3); dump(&b, sh_scale_by_id("major"), 6, "hand"); }
  }
  return 0;
}
