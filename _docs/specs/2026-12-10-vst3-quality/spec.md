# Plugin 0.3.0: speed, the DAW's bar lines, exact microtonal MIDI, the window

Status: done (2026-12-10), except the two items under "not done".

Flah, 2026-12-10: "squeeze the most badassery into the vst3 version. should be smooth as butter, quick to load, not
laggy, easy on CPU load of a daw, and i want accurate microtonal note midi being sent ... make sure the groove templates
for drums are locking in with the DAW tempo and time signature settings etc. or the option to override ... make it a
clean and intuitive interface, feel free to spread out".

## What a person can do

- Put Slimehedron on a track and leave it: playing it costs a few percent of one core; stopped, nothing.
- Set any time signature in the DAW, change it mid-song: the band's bars land on the DAW's bar lines. Or pick a meter
  over the DAW's.
- Record Slimehedron's MIDI out of a microtonal scale and hear it exact: MPE into an MPE synth, or MTS-ESP into any
  MTS-ESP synth.
- See the whole studio at once in a bigger window; the tank moves at the screen's rate.

## Done means (numbers; measured)

| | target | measured |
|---|---|---|
| CPU playing (studio_bench, 20 s, 512 blocks) | <= 6 % of one core | 5.3 % (was 20.2 %) |
| CPU stopped, tail rung out | ~0, output flagged silent | sleeps after 0.5 s under -120 dB; zeros; constant_mask |
| reverb / oversampler vs the old math | within 1e-6 of the signal | yes (core tests) |
| bars on the DAW's bar lines after a meter change | kicks on 16, 19, 22, 25 (3/4 from beat 16) | yes (core + plugin) |
| meters that play drums | every n/2, n/4, n/8, n/16, n = 1..19 | yes (meter.rs test) |
| MPE pitch accuracy | within 0.6 cents | yes (midiout + studio tests) |
| MTS-ESP: two pitches never on one key | yes | yes (midiout test) |
| window pictures a second | 60 | 59-60 (gui_host) |
| window open to first picture | < 1 s | ~0.45 s (gui_host) |
| VST3 host / Steinberg validator | 26/26, 0 failed | 26/26, 537/0 |

## Suites

`cargo test --release --workspace` (core 123, plugin 9; the MTS-ESP one `--ignored`), `make-installer.cmd` (VST3 host),
the validator, `studio_bench`, `fx_bench`, `gui_host` (frame rate, load time, a picture). Old tests that asserted the
old behaviour: none (the 4/4 tests use 4/4 from beat 0, the same bars either way).

## Not done

- Done 2026-12-14: curved solids (the site's hypSolidSub: the hyperbolic ball, faces flat in Klein coordinates, drawn
  bent; studio test every_solid_curves_in_curved_space, sabotaged 3 ways: flat physics, flat faces, a straight slice)
  and the Penrose stairs as Penrose drew them (the site's penIso / penBlock / penFrame / penWhere in the window;
  looked at in gui_host).
- Done 2026-12-14: a solid in portal space (the site's wormFaces / wormPlace / solidSub's wormAt: the holes on its
  faces, gliding face to face; test a_solid_in_portal_space_carries_notes_through_its_faces, sabotaged 3 ways: holes
  off the faces, faces that never swallow, out of the same hole).
- Not checked by a machine: MTS-ESP end to end (loading the DLL here was blocked), MPE into a real MPE synth, Studio
  One, the installer run (UAC).
