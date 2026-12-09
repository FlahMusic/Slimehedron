# 0015 The plugin ships as a VST3 only

Status: accepted 2026-12-09. Amends 0006's format line ("CLAP first, VST3 via clap-wrapper").

Flah, 2026-12-09: "I want VST3 only, idk wtf clap is or care. just vst3 for now".

- What Flah builds and installs is `Slimehedron.vst3` (Steinberg's folder layout), in `C:\Program Files\Common Files\VST3`.
  No `.clap` is shipped or installed; the install script retires the old milestone 1b `Slimehedron.clap`.
- The Rust code still speaks CLAP inside: clap-wrapper (MIT) links the plugin's static library into the VST3 and finds
  `clap_entry` in its own file. Rewriting the plugin layer against the VST3 interfaces by hand would buy nothing a host
  can tell apart, and the Rust tests already drive the CLAP entry point. Built with Steinberg's SDK 3.8 (MIT, Oct 2025).
- The plugin must be self-contained: if `clap_entry` is missing, clap-wrapper quietly loads any `Slimehedron.clap` it
  finds in the CLAP folders instead. `slimehedron-vst3-test` checks for it (sabotaged: red).
- The plugin has a parameter list, empty for now: without one, clap-wrapper tells the host every MIDI CC maps to a
  parameter that does not exist (Steinberg's validator: red).
- Rules out for now: shipping CLAP, AU, AAX. Revisit when someone asks for another format.
