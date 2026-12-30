/* SPDX-License-Identifier: LicenseRef-FlahMusic */
/* Slimehedron for the FM-1: the sound engine (sound.c), all of it ours. Four parts (melody, bass, chords, drums), each
 * with its own sound, envelope, filter, drive, effect and sends; a tempo delay, a room, a limiter. No samples.
 * The conductor (slime.c) and the screen (slime_ui.c) set the numbers below; the audio render reads them each block.
 * Everything here is single precision, written for the chip's FPU. */
#ifndef SLIME_SOUND_H
#define SLIME_SOUND_H
#include <stdint.h>
#define SY_FS 44100
#define SY_CB 32u                /* a control block: samples (0.73 ms). Notes start on one, levels glide across one */
enum { SY_MEL, SY_BASS, SY_CHORD, SY_DRUM, SY_NPART };
enum { SY_ATK, SY_DEC, SY_SUS, SY_REL, SY_GLIDE, SY_NENV };
typedef struct {
    int16_t level;               /* the fader: half decibels, 100 = as made */
    int8_t pan, filt;            /* -64..63; the filter: below 0 a low-pass closing, above 0 a high-pass, 0 open */
    uint8_t mute, drive, echo, space;   /* 0..127 */
    uint8_t kind, amount;        /* the effect (SY_FX_*) and how much, 0..127 */
    uint8_t env[SY_NENV];        /* attack, decay, sustain, release, glide: 0..127 */
    uint8_t sound;               /* synth parts: which of the part's sounds */
    int16_t bend;                /* -8192..8191: +-2 semitones, glided */
} sy_part_t;
enum { SY_FX_OFF, SY_FX_CHORUS, SY_FX_PHASER, SY_FX_FLANGER, SY_FX_CRUSH, SY_FX_WARM, SY_FX_FUZZ, SY_FX_FOLD, SY_NFX };
typedef struct {
    int16_t bpm;                 /* 40..200 */
    uint8_t dtime, repeats;      /* the delay: SY_DTIME's place, its feedback 0..120 */
    uint8_t size, damp;          /* the room: 0..127, how dark */
    uint8_t punch;               /* the kick pumping the band, 0..127 */
    uint8_t drums;               /* the drums' level, linear, 100 = 1 */
    uint8_t kit;                 /* the rhythm (band_tables.h's order): its drum sounds and trims */
    int16_t key;                 /* the key's MIDI note (the ride cymbal is tuned to it) */
    uint8_t drum_bus;            /* the drums' glue and EQ, on or off */
} sy_glob_t;
extern sy_part_t sy_p[SY_NPART];
extern sy_glob_t sy_g;
#define SY_NDTIME 9u
extern const char *const SY_DTIME_NAME[SY_NDTIME];
extern const uint8_t SY_NSOUND[3];

void sy_init(void);
void sy_sound(uint32_t part, uint32_t i);                 /* a synth part's sound: its envelope and sends come with it */
const char *sy_sound_name(uint32_t part, uint32_t i);
void sy_sends_of(uint32_t part, uint8_t *drive, uint8_t *echo, uint8_t *space);   /* the sound's own */
void sy_on(uint32_t part, uint32_t note, float cents, uint32_t vel);   /* cents: off the note, any amount */
void sy_off(uint32_t part, uint32_t note);
void sy_quiet(void);                                      /* everything let go */
void sy_drum(uint32_t gm_note, uint32_t vel);
void sy_click(int strong);
uint32_t sy_keys_ringing(uint32_t lowest, uint32_t n);     /* bit k: the melody holds note lowest + k */
int sy_silent(void);                                      /* nothing to hear for a while (the delay and room too) */
void sy_block(float *l, float *r);                        /* SY_CB samples, 1.0 = full scale, already limited */

/* the drum kit's own controls (slime_drums.c) */
extern volatile uint8_t sd_tone, sd_decay;                /* the kit's sound (0xFF: the rhythm's own); 4..16: x decay / 8 */
extern volatile int8_t sd_tune;                           /* semitones */
#define SD_TUNE_MIN (-2)
/* measuring (the bench): the drum bus's peak in, its deepest reduction; a multiplier on its threshold */
extern float sy_glue_peak, sy_glue_worst, sy_glue_scale, sy_pres_db, sy_limit_worst;
extern float sy_sound_db[3][16];                          /* the sounds' own trims (sound_trim.h), for the bench to change */
float sy_exp2(float x);
float sy_log2(float x);
#endif
