# 06 The tank in Studio One

Status: ready
Blocked by: 05, 07
Spec: `../spec.md`

`slimehedron-plugin`: read the transport (CLAP's, which the VST3 wrapper fills from the host; tempo, playing, song position) each block, feed it to the core
engine, and mix the tank with the direct MIDI voice (unchanged). Update `vst/README.md`.

Tests (CLAP entry point): stopped means no hits. Play from 0 twice gives identical blocks. A tempo change speeds
the balls up within one tick. The step 1b tests still pass. Shipped as a VST3 (ADR 0015): `build-vst3.cmd` green (slimehedron-vst3-test), Steinberg's
validator 0 failed (vst/README.md).
Not checked by a machine: Flah loads the VST3 in Studio One, presses play and stop, and listens.
