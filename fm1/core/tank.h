/* Slimehedron for the FM-1: the tank in normal space ((c) 2026 FlahMusic, all rights reserved).
 * The plugin's headless tank (vst/slimehedron-core/src/tank/mod.rs, itself the web's step(): the 3D prism, a polygon
 * pushed back into a box with a front and a back pane) line for line. Every wall is a note; a ball ringing a wall is a
 * hit. The auto-notes melody floats balls in toward the wall it wants, beat lock steers each ball's speed so its next
 * note lands on the grid, quantize holds a note that lands just short of a grid line, a wall opens every 8 bars and
 * heals 24 later, and the goo fills the tank and slows the balls.
 * One seam: sh_tank_init with settings and a seed, sh_tank_tick once per 60 Hz physics step with the clock, which
 * returns that tick's hits; sh_tank_on_bar at every bar line. The web's pixel units are kept (a 720 px tank, R 300).
 * Checked against the plugin by fm1/host/check-tank.js, number for number. All double for now (the device's float
 * question is ticket 08's, measured in fm1-emu). No malloc. */
#ifndef SH_TANK_H
#define SH_TANK_H
#include <stdint.h>
#include "music.h"
#include "melody.h"
#include "sing.h"
#include "goo.h"

#define SH_TW       720.0
#define SH_TH       720.0
#define SH_TCX      (SH_TW / 2.0)
#define SH_TCY      (SH_TH / 2.0)
#define SH_TR       300.0                 /* corner radius */
#define SH_BR       9.0                   /* ball radius */
#define SH_TBOXD    (SH_TR * 1.2)         /* depth, front pane to back pane */
#define SH_FIXED    (1000.0 / 60.0)       /* one physics tick, ms */
#define SH_MAXBALLS 12                    /* most balls the auto-notes keep in the air */
#define SH_BALLCAP  (SH_MAXBALLS + 4)     /* most balls at all */
#define SH_QLATE    40.0                  /* a hit this soon after a grid line counts as on it (ms) */
#define SH_QWAIT    45.0                  /* the most a held note waits for the next grid line (ms) */
#define SH_MAXWALLS 16
#ifndef SH_MAXHITS
#define SH_MAXHITS  64                    /* hits kept from one tick (the device build keeps 32: 72 B each) */
#endif

typedef struct {
  int walls; const sh_scale *scale; int octs;
  double div, swing; int quantize;
  double spin;                    /* -100..100; turns spin * 0.0003 radians a tick */
  double chaos;                   /* how far a bounce knocks a ball off its angle */
  int vel_rand; int vel_fix, vel_min, vel_max;
  int auto_notes;
  int space;                      /* SH_SPACE_NORMAL, or SH_SPACE_PORTAL: two wormholes glide round the walls */
  int worm_hold;                  /* portal space: the beats a wormhole rests on its wall before it moves (the web: 1) */
  int worm_pop;                   /* portal space, the FM-1's (0: the web's two gliding holes): SH_NWORM bigger holes, each
                                   * closing and popping open on a random free wall, a trip timed to come out on the grid */
  int guard;                      /* the FM-1's wall guard (0: the plugin's tank, number for number): a turning wall pushes
                                   * the notes it sweeps back in (the web's spinContain), a note rattling in a corner is
                                   * thrown back toward the middle, and a note that has come to rest melts into the goo */
  double busy;                    /* the guard's room: its aim of notes a bar, against the web's 8 (1: the web's) */
  int worm_max;                   /* worm_pop: at most this many holes open at once (0: SH_NWORM; the FM-1: 2, Flah 2026-11-25
                                   * "the portals are literally way too often") */
  uint32_t shard;                 /* a SHARD, the FM-1's (0: a regular polygon): its corners at angles off the even step by up
                                   * to 35% of it, from this number, so its sides are all different (still convex) */
  int wall_hp;                    /* WALL HP, the FM-1's (0: the plugin's walls, opening every 8 bars, healing every 24): the
                                   * walls share this many hits, each wall round(wall_hp / walls), at least 2; a wall's notes
                                   * use them up, at 0 it breaks open for 2 bars, the notes that leave fall away, then it heals
                                   * whole (Flah 2026-11-25: fewer walls, tougher: 48 -> a triangle 16, a hexagon 8, 12 walls 4) */
} sh_tank_settings;
#define SH_SPACE_NORMAL 0
#define SH_SPACE_PORTAL 1

/* studio with the slime on, at the plugin's start state */
sh_tank_settings sh_tank_defaults(void);

typedef struct {
  double cents; int vel;
  double imp, goo;                /* how hard (0..1), how gooed-up the ball was (0..1) */
  int pane, wall;                 /* a front/back pane chime; which wall (-1 for a pane) */
  double at_ms, sound_ms;         /* when the ball hit; when the note sounds (the next grid line if held) */
  double grid_ms, hit_grid_ms;    /* how far the note, and the hit, are from the nearest grid line */
  uint32_t ball;                  /* the ball that rang it (its id; 0: none) */
} sh_hit;

typedef struct sh_wall {
  double ax, ay, bx, by, nx, ny;  /* corners; unit normal into the tank */
  int deg; double cents, flash;
  int broken; double reform;      /* an open gap (silent, balls pour through); healing 0..1, catches again past 0.55 */
  int hp; double open_until;      /* wall_hp: the hits left before it breaks; broken, the ms it heals at */
} sh_wall;

typedef struct sh_ball {
  double x, y, z, vx, vy, vz;     /* z: 0 = front pane, 1 = back pane */
  double tq, tg;                  /* beat lock's speed factor (0.8..1.22) and the grid line it aims at (0 = none) */
  uint32_t bl;
  double last_hit, last_pane; uint32_t pane_n;
  double visc;                    /* how thick a goo this ball tolerates (0 = not met it yet) */
  /* in a wormhole (portal space): which hole it went into, when, for how long, and the frame it is carried across in */
  int warp, wa, wb; double wt0, wdur, wc[3], wn[3], wt1[3], wv[3], wspd;   /* wb: the hole it is to come out of */
  double spit;                    /* when it last came out of one (the draw swells it back), or -inf */
  uint32_t id;                    /* its own number, from 1 */
  double rat[4]; uint32_t rat_n;  /* the guard: its last four wall hits (ms), to hear a rattle */
  uint32_t still;                 /* the guard: ticks it has crawled (under a fifth of the tempo's speed) */
  int sw_wall; double sw_t;       /* the guard: the turning wall last pushing it, when (a push that goes on is one note) */
  uint8_t autob;                  /* an auto-notes ball (the room melts these, never a hand's) */
  uint8_t gone;                   /* wall_hp: it left through a break: no wall holds it, it falls away and is removed */
  uint8_t ln; double st, sc;       /* THE TANK SINGS (sing.h): it just bounced; the note it is about to ring: when (0: unknown), which */
} sh_ball;

/* a wormhole (portal space): it rests mid-wall and glides to a neighbouring wall every s.worm_hold beats (the web: 1;
 * the web has two). worm_pop: it closes and opens again on a random free wall instead, SH_NWORM of them */
#define SH_NWORM 4
typedef struct {
  double x, y, z, n[3], t1[3];    /* where it is (box-local, from the middle), its wall's inward normal, along the wall */
  double rad, want, cents;        /* how open it is, how open it is going to be (px), its wall's note */
  int wall, from, at, dir;        /* its wall now; the walls it is gliding from and to; which way round it tends */
  double za, zb;                  /* its depth gliding from, to */
  double suck, spit, pre;         /* for the draw: just swallowed a ball, just spat one, about to */
  double tt; int64_t life;        /* worm_pop: where along its wall (0..1), and which of its lives it is on */
} sh_worm;

typedef struct {
  sh_tank_settings s;
  sh_rng rng;
  sh_wall walls[SH_MAXWALLS]; double vx[SH_MAXWALLS], vy[SH_MAXWALLS]; int n;
  double rot, rot_v;
  sh_ball balls[SH_BALLCAP]; int nb;
  sh_hit hits[SH_MAXHITS]; int nh;
  double bpm; int playing; double now;
  double last_tick; uint64_t tick_count;
  int broken_order[SH_MAXWALLS], broken_n;
  uint64_t wall_bars; double last_break;
  int home_root_deg;              /* set it with sh_tank_set_chord */
  sh_sing sing;                   /* the ear that turns bounces into a line */
  sh_melody melody; int has_mel_next; double mel_next; uint64_t mel_step_n;
  int aim_deg;
  double phi;                     /* the view's slow lean: the balls fall toward its "down" as the goo grows heavy */
  int worm_on, worm_key; int64_t worm_beat; double worm_open; sh_worm worm[SH_NWORM]; int worm_n;   /* portal space: worm_n holes */
  uint32_t next_id;               /* the next ball's id */
  uint32_t thrown, melted;        /* the guard's work: rattles thrown back to the middle, notes melted at rest */
  uint32_t walls_broke, fell;     /* wall_hp: walls broken by their hits; notes that fell out through one */
  /* THE ROOM (the guard, the web's auto adjuster): how many auto-notes balls this shape needs for about 8 notes a bar,
   * measured over the last 8 bars; over the room the oldest auto ball melts into the goo */
  int room; uint32_t a_hits, a_bticks, r_hits[8], r_bticks[8], r_n;
  sh_goo goo;
  /* the FM-1's live reshape (sh_tank_reshape): how far the glide is (1: none), the walls to hand over to when it ends
   * (0: none), their shard, each corner's start and end, unturned, from the middle */
  double mo_k; int mo_n; uint32_t mo_shard; double mo_ax[SH_MAXWALLS], mo_ay[SH_MAXWALLS], mo_bx[SH_MAXWALLS], mo_by[SH_MAXWALLS];
  double liq;                     /* the FM-1's liquid (0: none, the plugin's tank): how settled it makes the notes, 0..1 */
} sh_tank;

void sh_tank_init(sh_tank *t, sh_tank_settings s, uint64_t seed);
/* play from here: the grid starts on this moment */
void sh_tank_start(sh_tank *t, double now_ms);
/* one 60 Hz step; returns the hit count, the hits in t->hits */
int  sh_tank_tick(sh_tank *t, double now_ms, double bpm, int playing);
/* the band's chord (a scale step) and the one after the next bar line */
void sh_tank_set_chord(sh_tank *t, int now, int next);
void sh_tank_set_tones(sh_tank *t, const double *now, int n, const double *next, int m);
/* one bar has passed: a wall opens every 8 bars, the oldest gap heals every 24 */
void sh_tank_on_bar(sh_tank *t);
/* a ball from the middle in a random direction at the tempo's speed; 0 = the tank is full */
int  sh_tank_add_ball(sh_tank *t);
int  sh_tank_add_ball_at(sh_tank *t, double x, double y, double z, double vx, double vy, double vz);
int  sh_tank_inside(const sh_tank *t, double x, double y);
/* wall_hp: a whole wall's hits in this shape (round(wall_hp / walls), at least 2) */
int  sh_tank_wall_hp_full(const sh_tank *t);
/* open wall wi now for `beats` beats (a third of the walls at most, two standing); 1 = opened */
int  sh_tank_open_wall(sh_tank *t, int wi, double now, double beats);
/* the FM-1's live reshape: a new shape (walls, shard; a scale, or NULL to keep it) gliding in from the one there now; the
 * notes in the air, the holes and the clock go on */
void sh_tank_reshape(sh_tank *t, int walls, uint32_t shard, const sh_scale *scale);
int  sh_tank_morphing(const sh_tank *t);
void sh_tank_morph_finish(sh_tank *t);   /* the glide done now (stopped: no ticks to glide on) */
/* every auto-notes ball melts away now (not one in a wormhole); returns how many */
int  sh_tank_melt_autos(sh_tank *t);

#endif
