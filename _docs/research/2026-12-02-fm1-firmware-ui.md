# How the popular FM-1 firmwares lay out the screen (2026-12-02)

Asked by Flah: "do some research on most popular FM1 firmwares and how they are utilizing what is available, and do some
touch ups on ours to make it cleaner and more like an actual polished product". Sources are thin on screen details
(most coverage is news posts and forum threads); what is quoted below is what they actually say.

## What they do
- **Felucca** (Hügelton, open source, 1.7.0; SLOOP is built on it). Page buttons cycle a button's pages ("Page buttons
  act when let go"); HOME returns home; HOLDING a button opens a layer (hold SEQ: SEQ TOOLS, hold SAVE: UNDO); the four
  knobs act on the current page. Pages have **short uppercase names** (HOME, MIXER, CLOCK, SONG, PRESETS); layers list
  their functions by key ("D4: MIDI LEARN"). A flat UI, one typeface, palettes. It also runs in the browser (WASM).
  Source: https://github.com/hugelton/Felucca/wiki/Controls
- **SLOOP**: users single out "the bigger UI" as the reason it is easy; Groove OS was criticised because its "font is
  super super tiny". Source: https://www.elektronauts.com/t/m-vave-fm-1/252170?page=26
- **Melodee** ("intuitive groovebox"): each button one job (GLO levels, FX per track, ARP per track, PRESETS patches),
  combos for the rest (SEL + CHRD chord mode, SEQ + LEN). Source: https://www.matrixsynth.com/2026/10/every-fm-1-firmware-should-be-as-easy.html
- **Groove OS**: the keyboard as controls (white keys drop tracks in/out, black keys launch scenes; 16 white keys are
  steps). Source: https://synthanatomy.com/2026/10/groove-os-turns-the-m-vave-fm-1-into-an-8-track-groovebox.html
- Others: Baud Girl FM-1+VA, OMNI (Omnichord), X0X (https://sonicstate.com/news/2026/09/29/free-custom-firmware-for-mvave-fm-1-/).

## What the common ground says for Slimehedron
1. One word a knob, one short name a page. The screen is 240 px; in SLOOP's small font (8 px a letter) the top line
   holds 29 letters and a knob's column 7. Anything longer is cut, and a cut word reads as broken. Now enforced by
   `fm1/firmware/text-check.sh`.
2. A knob change says WHAT and the VALUE ("auto notes on"), nothing more on the top line. A sentence of help belongs on
   the page's own line under the tank (the panel's line across), never on the top line.
3. Big type beats more information (SLOOP vs Groove OS).
4. One button, one page; the same button again: the page's next view (we already do this, as Felucca does). The view a
   button opens on should be the one people reach for first (SEQ opens on the kit: Flah 2026-12-01).
5. The keyboard as controls on a page (our DRUMS steps, MIXER mutes) matches Groove OS and Melodee.
