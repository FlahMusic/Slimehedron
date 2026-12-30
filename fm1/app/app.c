/* SPDX-License-Identifier: LicenseRef-FlahMusic */
/* Slimehedron for the FM-1: the app, on fm1-base. Our core (fm1/core) and our sound engine (sound.c) are units of their
 * own; the conductor (slime.c) and the screen (slime_ui.c) are here, in the base's unit, for its lcd, font and flash. */
#include <string.h>
#include "sound.h"
#include "slime_hw.c"
#include "slime.c"
#include "slime_ui.c"

void app_init(void) { sy_init(); }

/* 256 frames as eight control blocks: our notes first (slime_hook), then the sound */
void app_render(int32_t *lr, uint32_t n, uint32_t master_q12)
{
    static float l[SY_CB], r[SY_CB], gain;
    uint32_t i, k, t0 = plat_ticks24(), us;
    float to = (float)master_q12 * (8388607.0f / 4096.0f), step = (to - gain) / (float)n;
    slime_hook(n);
    for (k = 0; k + SY_CB <= n; k += SY_CB) {
        PLAT_FAR(sy_block)(l, r);
        for (i = 0; i < SY_CB; i++) {
            gain += step;                          /* MASTER glides across the block */
            *lr++ = (int32_t)(l[i] * gain);
            *lr++ = (int32_t)(r[i] * gain);
        }
    }
    gain = to;
    us = (plat_ticks24() - t0) / PLAT_TICKS_PER_US;
    if (us > sl_au_max) sl_au_max = us;
    if (us > SL_AU_DEADLINE) sl_au_late++;
    sl_au_n++;
}

void app_panic(void)
{
    sl_run = 0;
    sy_quiet();
}

void app_splash(void) { slime_splash(); }
void app_ui_init(void) { sl_redraw = 1; }       /* (also after an update that installed nothing: all drawn again) */
void app_frame(void) { slime_ui(); }
void app_input_only(void) { slime_poll(); }
void app_say(const char *a, const char *b) { sl_say(a ? a : "", b); }
