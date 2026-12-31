/* SPDX-License-Identifier: LicenseRef-FlahMusic */
/* Slimehedron for the FM-1: the sound bench on this pc: our conductor (slime.c), band, tank and sound engine (sound.c),
 * nothing else; no FM-1, no base.
 *   bench song  OUT.wav|- BARS SCALE WALLS BPM SEED      the tank playing; prints a line of numbers
 *   bench pitch SCALE SOUND                 every degree alone: wanted Hz, measured Hz, cents off
 *   bench note  PART SOUND MIDI             one note held 1 s of 3, mono f32 on stdout
 *   bench hit   KIT NOTE                    one drum, 1 s, mono f32 on stdout
 *   bench sounds | scales                   the lists, checked
 * song's settings (environment): SL_KIT name, SL_ONLY mel|bass|comp|drums, SL_MELI / SL_BASSI / SL_COMPI a sound,
 * SL_WALLHP, SL_FILL 0..1, SL_FXP part:preset, SL_STRESS kind:filter, SL_ARP pat:rate:oct:gate, SL_JOURNEY, SL_NOFINE,
 * SL_GLUEMEAS, SL_NOPRES, SL_HUMAN, SL_HLOG file. Build: tests/build-bench.sh */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <time.h>
static uint32_t bench_ms;
static uint32_t plat_lock(void) { return 0; }
static void plat_unlock(uint32_t f) { (void)f; }
static void plat_midi_out(uint32_t p) { (void)p; }
static int32_t clamp(int32_t v, int32_t lo, int32_t hi) { return v < lo ? lo : v > hi ? hi : v; }
#define SL_NOW bench_ms
#define SL_BIG
static FILE *sl_hlog;
#define SL_LOG(...) do { if (sl_hlog) fprintf(sl_hlog, __VA_ARGS__); } while (0)
#include "../sound.h"
#include "../slime.c"

static void wav_head(FILE *f, uint32_t frames)
{
    uint32_t n = frames * 4u, v; uint16_t s;
    fwrite("RIFF", 1, 4, f); v = 36u + n; fwrite(&v, 4, 1, f); fwrite("WAVEfmt ", 1, 8, f);
    v = 16; fwrite(&v, 4, 1, f); s = 1; fwrite(&s, 2, 1, f); s = 2; fwrite(&s, 2, 1, f);
    v = FS; fwrite(&v, 4, 1, f); v = FS * 4u; fwrite(&v, 4, 1, f); s = 4; fwrite(&s, 2, 1, f); s = 16; fwrite(&s, 2, 1, f);
    fwrite("data", 1, 4, f); fwrite(&n, 4, 1, f);
}
/* loudness as _dev/dev-mix.js measures it: the mono mix through ITU-R BS.1770's two filters, ungated */
typedef struct { double b0, b1, b2, a1, a2, x1, x2, y1, y2; } biq;
static double run(biq *f, double x)
{
    double y = f->b0 * x + f->b1 * f->x1 + f->b2 * f->x2 - f->a1 * f->y1 - f->a2 * f->y2;
    f->x2 = f->x1; f->x1 = x; f->y2 = f->y1; f->y1 = y;
    return y;
}
static biq k_shelf(void)
{
    double A = pow(10.0, 4.0 / 40.0), w = 2.0 * M_PI * 1681.97 / FS, c = cos(w), al = sin(w) / 2.0 * sqrt(2.0), q = 2.0 * sqrt(A) * al;
    double a0 = (A + 1) - (A - 1) * c + q;
    biq f = {A * ((A + 1) + (A - 1) * c + q) / a0, -2 * A * ((A - 1) + (A + 1) * c) / a0, A * ((A + 1) + (A - 1) * c - q) / a0,
             2 * ((A - 1) - (A + 1) * c) / a0, ((A + 1) - (A - 1) * c - q) / a0, 0, 0, 0, 0};
    return f;
}
static biq k_hp(void)
{
    double w = 2.0 * M_PI * 38.13 / FS, c = cos(w), al = sin(w), a0 = 1 + al;
    biq f = {(1 + c) / 2 / a0, -(1 + c) / a0, (1 + c) / 2 / a0, -2 * c / a0, (1 - al) / a0, 0, 0, 0, 0};
    return f;
}
/* the pitch of a steady tone: its phase's drift against the wanted frequency, by two windows 0.5 s apart; the strongest of
 * the first four partials (so a bright sound is measured on what it has) */
static double cents_off(const float *x, int n, double want)
{
    int h, best = 1, i, w = n / 2; double bm = 0, off = 0;
    for (h = 1; h <= 4; h++) {
        double re[2] = {0, 0}, im[2] = {0, 0}, m, d; int k;
        for (k = 0; k < 2; k++) for (i = 0; i < w; i++) {
            double ph = 2.0 * M_PI * want * h * (i + k * w) / FS, win = 0.5 - 0.5 * cos(2.0 * M_PI * i / w);
            re[k] += win * x[i + k * w] * cos(ph); im[k] -= win * x[i + k * w] * sin(ph);
        }
        m = hypot(re[0], im[0]) + hypot(re[1], im[1]);
        d = atan2(im[1], re[1]) - atan2(im[0], re[0]);
        while (d > M_PI) d -= 2.0 * M_PI;
        while (d < -M_PI) d += 2.0 * M_PI;
        if (m > bm) { bm = m; best = h; off = 1200.0 * log2(1.0 + d / (2.0 * M_PI) / ((double)w / FS) / (want * h)); }
    }
    (void)best;
    return bm / n < 1e-6 ? 9999.0 : off;
}
static int env_i(const char *k, int d) { const char *v = getenv(k); return v ? atoi(v) : d; }
static float bl[CTL], br[CTL];

int main(int argc, char **argv)
{
    const char *cmd = argc > 1 ? argv[1] : "";
    uint32_t i, k;
    sy_init();
    if (!strcmp(cmd, "sounds")) {
        uint32_t p, j;
        for (p = 0; p < 3; p++) for (j = 0; j < SY_NSOUND[p]; j++) printf("%u %u %s\n", p, j, sy_sound_name(p, j));
        return 0;
    }
    if (!strcmp(cmd, "scales")) {           /* every key and MIDI note lands on a degree of its scale, in every key */
        uint32_t bad = 0; int root, m, d;
        for (i = 0; i < SL_NSCALE; i++) {
            const sh_scale *sc = sh_scale_by_id(SL_SCALES[i]);
            if (!sc) { printf("missing %s\n", SL_SCALES[i]); bad++; continue; }
            for (root = 52; root <= 64; root++) for (m = 0; m < 128; m++) {
                double c = sl_snap_cents(sc, m, root), in = fmod(fmod(c, 1200.0) + 1200.0, 1200.0); int hit = 0;
                for (d = 0; d < sc->n; d++) if (fabs(in - sc->cents[d]) < 0.01 || fabs(in - sc->cents[d] - 1200.0) < 0.01) hit = 1;
                if (!hit) bad++;
            }
        }
        printf("scales %u bad %u\n", (unsigned)SL_NSCALE, bad);
        return bad != 0;
    }
    if (argc >= 4 && !strcmp(cmd, "hit")) {
        static float buf[FS];
        sy_g.kit = (uint8_t)atoi(argv[2]); sy_g.drum_bus = 0; sy_p[SY_DRUM].space = 0; sy_p[SY_DRUM].echo = 0;
        sy_drum((uint32_t)atoi(argv[3]), 110);
        for (i = 0; i + CTL <= FS; i += CTL) { sy_block(bl, br); for (k = 0; k < CTL; k++) buf[i + k] = bl[k] + br[k]; }
        fwrite(buf, sizeof buf, 1, stdout);
        return 0;
    }
    if (argc >= 5 && !strcmp(cmd, "note")) {
        static float buf[FS * 3]; uint32_t p = (uint32_t)atoi(argv[2]);
        sl_part_sound(p, (uint32_t)atoi(argv[3])); slime_levels();
        if (env_i("SL_DRY", 0)) { sy_p[p].echo = 0; sy_p[p].space = 0; }
        for (i = 0; i < 64; i++) sy_block(bl, br);
        sy_on(p, (uint32_t)atoi(argv[4]), 0.0f, 100);
        for (i = 0; i + CTL <= FS * 3; i += CTL) {
            if (i / CTL == FS / CTL) sy_off(p, (uint32_t)atoi(argv[4]));
            sy_block(bl, br); for (k = 0; k < CTL; k++) buf[i + k] = bl[k] + br[k];
        }
        fwrite(buf, sizeof buf, 1, stdout);
        return 0;
    }
    if (argc >= 6 && !strcmp(cmd, "held")) {                /* held part sound note seconds: one dry note held, left and right (tones-check.sh) */
        uint32_t p = (uint32_t)atoi(argv[2]), n = (uint32_t)atoi(argv[5]) * FS;
        sl_part_sound(p, (uint32_t)atoi(argv[3])); slime_levels(); sy_p[p].echo = sy_p[p].space = 0; sy_p[p].kind = 0;
        for (i = 0; i < 64; i++) sy_block(bl, br);
        sy_on(p, (uint32_t)atoi(argv[4]), 0.0f, 100);
        for (i = 0; i + CTL <= n; i += CTL) { sy_block(bl, br); for (k = 0; k < CTL; k++) { float o[2] = {bl[k], br[k]}; fwrite(o, sizeof o, 1, stdout); } }
        return 0;
    }
    if (argc >= 4 && !strcmp(cmd, "pitch")) {
        const sh_scale *sc = sh_scale_by_id(argv[2]); static float mono[FS]; int deg, wi = 0; double worst = 0; uint32_t p = (uint32_t)env_i("SL_PART", 0);
        if (!sc) return 2;
        for (deg = 0; deg <= sc->n; deg++) {
            double cents = sh_cents_for_degree(sc, deg), want = 440.0 * pow(2.0, -9.0 / 12.0 + cents / 1200.0), off; int note, fine, n = 0;
            sy_init(); sl_part_sound(p, (uint32_t)atoi(argv[3])); slime_levels(); sy_p[p].echo = sy_p[p].space = 0; sy_p[p].kind = 0;
            sl_root = 60; sl_split(cents, &note, &fine);
            if (getenv("SL_NOFINE")) fine = 0;
            for (i = 0; i < 64; i++) sy_block(bl, br);
            sl_note_on(p, (uint32_t)note, 100, fine);
            for (i = 0; i < FS * 5 / 4; i += CTL) { sy_block(bl, br); if (i >= FS / 8) for (k = 0; k < CTL && n < FS; k++) mono[n++] = bl[k] + br[k]; }
            off = cents_off(mono, n, want);
            if (getenv("SL_V")) printf("deg %d cents %.2f want %.3f off %.2f\n", deg, cents, want, off);
            if (fabs(off) > fabs(worst)) { worst = off; wi = deg; }
        }
        printf("worst %.2f cents at degree %d\n", worst, wi);
        return 0;
    }
    if (argc >= 8 && !strcmp(cmd, "song")) {
        int bars = atoi(argv[3]), bpm = atoi(argv[6]); const char *o = getenv("SL_ONLY");
        uint32_t frames = (uint32_t)((double)bars * 240.0 / bpm * FS) / CTL * CTL;
        sh_tank_settings s = sh_tank_defaults();
        FILE *f = strcmp(argv[2], "-") ? fopen(argv[2], "wb") : 0;
        double sum = 0, peak = 0, ksum = 0; clock_t t0; biq ks = k_shelf(), kh = k_hp();
        s.scale = sh_scale_by_id(argv[4]); s.walls = atoi(argv[5]); s.guard = 1; s.worm_hold = 8; s.wall_hp = env_i("SL_WALLHP", 48);
        if (!s.scale) { fprintf(stderr, "unknown scale\n"); return 2; }
        sy_g.bpm = (int16_t)bpm;
        sl_part_sound(SL_P_MEL, 0); slime_band_sounds(); sl_fx_preset(SL_P_DRUMS, 0);
        if (getenv("SL_MELI")) sl_part_sound(SL_P_MEL, (uint32_t)env_i("SL_MELI", 0));
        if (getenv("SL_BASSI")) sl_part_sound(SL_P_BASS, (uint32_t)env_i("SL_BASSI", 0));
        if (getenv("SL_COMPI")) sl_part_sound(SL_P_COMP, (uint32_t)env_i("SL_COMPI", 0));
        slime_band_start(getenv("SL_KIT") ? sh_band_kit_by_name(getenv("SL_KIT")) : 0, (uint32_t)strtoul(argv[7], 0, 10) * 2654435761u);
        if (getenv("SL_STRESS")) {          /* every knob a person can reach, at its worst */
            int c = 0, fl = 0; sscanf(getenv("SL_STRESS"), "%d:%d", &c, &fl);
            for (k = 0; k < 4; k++) { sl_fx x = {(int8_t)fl, 127, 127, 127, (uint8_t)c, 127}; sl_fxs[k] = x; sl_fx_apply(k); sl_mix[k] = 12; }
            sy_g.size = 127;
        }
        if (getenv("SL_FXP")) { int p = 0, j = 0; sscanf(getenv("SL_FXP"), "%d:%d", &p, &j); sl_fx_preset((uint32_t)p, (uint32_t)j); }
        if (getenv("SL_HUMAN")) sl_band.human = env_i("SL_HUMAN", 1);
        if (getenv("SL_ARP")) { int a[4] = {2, 1, 2, 60}; sscanf(getenv("SL_ARP"), "%d:%d:%d:%d", &a[0], &a[1], &a[2], &a[3]);
            sl_arp_on = 1; sl_arp_pat = (uint8_t)a[0]; sl_arp_rate = (uint8_t)a[1]; sl_arp_oct = (uint8_t)a[2]; sl_arp_gate = (uint8_t)a[3]; }
        if (getenv("SL_RAND")) {            /* randomize on: SHAPES:HANDS:DRUMS:CHORDS, 0..100 */
            int r[4] = {0, 0, 0, 0}; sscanf(getenv("SL_RAND"), "%d:%d:%d:%d", &r[0], &r[1], &r[2], &r[3]);
            for (k = 0; k < 4; k++) sl_rnd[k] = (uint8_t)(r[k] < 0 ? 0 : r[k] > 100 ? 100 : r[k]);
            sl_rand_on = 1;
        }
        if (getenv("SL_ARPKEYS")) {         /* keys held for the arp: a mask (bit k = F3 + k) */
            sl_arp_keys_tick((uint32_t)strtoul(getenv("SL_ARPKEYS"), 0, 0));
            if (getenv("SL_ARPHOLD")) { sl_arp_hold_key(); sl_arp_keys_tick(0); }
        }
        if (getenv("SL_JOURNEY")) sl_band.journey = sl_journey_bars((double)bpm);
        if (getenv("SL_HLOG")) sl_hlog = fopen(getenv("SL_HLOG"), "w");
        slime_levels();
        if (o) { sl_mute[SL_P_MEL] = strcmp(o, "mel") != 0; sl_mute[SL_P_BASS] = strcmp(o, "bass") != 0; sl_mute[SL_P_COMP] = strcmp(o, "comp") != 0; sl_mute[SL_P_DRUMS] = strcmp(o, "drums") != 0; slime_levels(); }
        if (getenv("SL_NOPRES")) sy_pres_db = 0.0f;
        if (getenv("SL_NOBUS")) sy_g.drum_bus = 0;
        if (getenv("SL_GLUEMEAS")) sy_glue_scale = 1e6f;
        slime_start(s, strtoull(argv[7], 0, 10), 60);
        if (f) wav_head(f, frames);
        t0 = clock();
        for (i = 0; i < frames; i += CTL) {
            int16_t pcm[CTL * 2];
            bench_ms = (uint32_t)((double)i * 1000.0 / FS);
            slime_schedule(SL_AHEAD_BLOCKS);
            if (i % (CTL * 32u) == 0u) {
                sl_slime_morph(1, getenv("SL_FILL") ? atof(getenv("SL_FILL")) : 0.0, i ? CTL * 32u * 1000u / FS : 0u);
                if (!getenv("SL_SWING")) sl_swing_tick(getenv("SL_RAND") ? sl_ramt(SL_R_DRUMS) : 0, bench_ms);
            }
            if (getenv("SL_SWING")) sl_swing_want = (float)atof(getenv("SL_SWING"));
            slime_play_block();
            sy_block(bl, br);
            for (k = 0; k < CTL; k++) {
                double m = run(&kh, run(&ks, (bl[k] + br[k]) * 0.5)), a = fabs(bl[k]), b = fabs(br[k]);
                ksum += m * m; sum += bl[k] * bl[k] + br[k] * br[k]; if (a > peak) peak = a; if (b > peak) peak = b;
                pcm[2 * k] = (int16_t)(bl[k] * 32767.0f); pcm[2 * k + 1] = (int16_t)(br[k] * 32767.0f);
            }
            if (f) fwrite(pcm, sizeof pcm, 1, f);
        }
        if (f) fclose(f);
        printf("lufs %.2f peak_db %.2f rms_db %.1f limit_db %.2f glue_peak_db %.2f glue_worst_db %.2f kit %s drum_hits %u bass_notes %u comp_notes %u "
               "hits %u notes %u per_bar %.2f late %u dropped %u x_realtime %.0f\n",
               -0.691 + 10.0 * log10(ksum / frames + 1e-20), 20.0 * log10(peak + 1e-10), 10.0 * log10(sum / (frames * 2.0) + 1e-20),
               sy_limit_worst, 20.0 * log10(sy_glue_peak + 1e-12), sy_glue_worst, sh_band_kit_name(sl_band.kit), sl_stat.drums_played, sl_stat.bass_notes,
               sl_stat.comp_notes, sl_stat.hits, sl_stat.mel_notes, (double)sl_stat.mel_notes / bars, sl_stat.late, sl_stat.dropped,
               (double)frames / FS / ((double)(clock() - t0) / CLOCKS_PER_SEC + 1e-9));
        return 0;
    }
    fprintf(stderr, "bench song|pitch|note|hit|sounds|scales\n");
    return 2;
}
