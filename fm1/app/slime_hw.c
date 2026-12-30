/* SPDX-License-Identifier: LicenseRef-FlahMusic */
/* Slimehedron for the FM-1: the panel's small helpers, over fm1-base's plat.h: what was just pressed, a knob that goes
 * further the faster it is turned, the lights gathered up and sent once a frame. */
#define SL_NOW plat_ms()
#define SL_BIG PLAT_POOL
static uint32_t sl_btn_was, sl_btn_now, sl_key_was;
static uint32_t sl_btn_edges(uint32_t *let_go)   /* the buttons that went down since the last look; those let go */
{
    uint32_t now = plat_buttons(), down = now & ~sl_btn_was;
    *let_go = sl_btn_was & ~now;
    sl_btn_was = sl_btn_now = now;
    return down;
}
static uint32_t sl_key_edges(void)
{
    uint32_t now = plat_keys() & 0x7FFFFFFu, down = now & ~sl_key_was;
    sl_key_was = now;
    return down;
}
/* d detents of a knob over a range of `steps`: one step each when turned slowly, more as the clicks come closer */
static int32_t sl_fast(uint32_t knob, int32_t d, int32_t steps)
{
    static uint32_t at[NE];
    static int8_t way[NE];
    uint32_t now = SL_NOW, n = (uint32_t)(d < 0 ? -d : d), gap;
    int32_t most = steps / 16, k;
    if (!d) return 0;
    gap = (now - at[knob % NE]) / n;
    k = way[knob % NE] != (d > 0 ? 1 : -1) || gap > 90u ? 1 : gap > 55u ? 1 + most / 4 : gap > 30u ? 1 + most / 2 : most;
    at[knob % NE] = now; way[knob % NE] = d > 0 ? 1 : -1;
    return d * (k < 1 ? 1 : k);
}
static uint32_t sl_lit_btn, sl_lit_key;
static void sl_led_btn(uint32_t b, int on) { if (on) sl_lit_btn |= 1u << b; else sl_lit_btn &= ~(1u << b); }
static void sl_led_key(uint32_t k, int on) { if (on) sl_lit_key |= 1u << k; else sl_lit_key &= ~(1u << k); }
static void sl_led_send(int playing)        /* every button glows a little, so the panel can be found in the dark */
{
    static uint32_t b0 = 0xFFFFFFFFu, k0;
    uint32_t b = sl_lit_btn;
    if (playing) b = (b & ~(1u << B_PLAY)) | LED_PLAY_GREEN;
    if (b == b0 && sl_lit_key == k0) return;
    b0 = b; k0 = sl_lit_key;
    plat_lights(b, sl_lit_key, (1u << NB) - 1u, 0u, 1);
}
static uint32_t sl_sum(const void *p, uint32_t n)   /* a record's check sum (FNV-1a) */
{
    const uint8_t *b = (const uint8_t *)p;
    uint32_t h = 2166136261u;
    while (n--) h = (h ^ *b++) * 16777619u;
    return h;
}
/* the audio side's own numbers: the longest render (us), renders over the deadline, renders made */
static volatile uint32_t sl_au_max, sl_au_late, sl_au_n;
#define SL_AU_DEADLINE (APP_BLOCK * 1000u / 44u - 13u)   /* 5,805 us for 256 frames */
