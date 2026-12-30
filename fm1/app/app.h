/* SPDX-License-Identifier: LicenseRef-FlahMusic */
/* Slimehedron for the FM-1: the app's half of the contract with fm1-base (its device/unity.c, host/plat_host.c). */
#pragma once
#include <stdint.h>
#include "plat.h"

#ifdef SL_WILD
#define APP_NAME "SLIME WILD"
#else
#define APP_NAME "SLIMEHEDRON"
#endif
#define APP_BLOCK 256u                          /* frames an audio block: 5.8 ms at 44.1 kHz */
#define APP_CANVAS_PX (240u * 72u)              /* two 16-row bands and the tank's view (slime_ui.c sl_view) */
#define APP_SPLASH                              /* our own first screen */
void app_splash(void);

/* what is kept in flash: the panel's calibration (the base's) and the session. The eight projects have two sectors of
 * their own in the data area (slime_ui.c SL_PJ_AT) */
enum { OBJ_PANEL, OBJ_SESSION, OBJ_NOBJ };
#define APP_STORE_MAP {0xFC000u, 0xDC000u}

void app_init(void);
void app_render(int32_t *lr, uint32_t n, uint32_t master_q12);
void app_panic(void);
void app_ui_init(void);
void app_frame(void);
void app_input_only(void);
void app_say(const char *a, const char *b);
