# Slimehedron plugin (work in progress)

A **VST3** instrument for Windows (ADR 0015: VST3 is the only format we ship). Play notes into it, the Slimehedron
synth voice comes out. No tank, no band, no window, no knobs yet.

## Build it (Windows)

Needs Rust, CMake and Visual Studio's C++ build tools (all already on the MSI).
Double-click **`build-vst3.cmd`** in this folder. The first run downloads Steinberg's VST3 SDK (MIT) and clap-wrapper
(MIT), about a minute. It builds, then plays notes into the result and checks the sound, and ends with:

    Built and checked: ...\vst\target\vst3\Release\Slimehedron.vst3

`Slimehedron.vst3` is a folder (Steinberg's bundle layout); the plugin is the file inside it,
`Contents\x86_64-win\Slimehedron.vst3`. Nothing else to install alongside: the C runtime is built in.

## Put it where Studio One looks

Right-click **`install-vst3.cmd`** -> **Run as administrator**. It copies the folder into
`C:\Program Files\Common Files\VST3` (the VST3 folder every Windows DAW scans) and renames an old
`Slimehedron.clap` from milestone 1b to `Slimehedron.clap.old`, so only the VST3 shows up.

Then in Studio One: put an instrument track down, find **Slimehedron** (vendor FlahMusic, under VST3 instruments),
play notes. If it doesn't show up, rescan plugins in Studio One's options.

## How it is put together

- `slimehedron-core`: the engine (synth, tank, music). No dependencies.
- `slimehedron-plugin`: the plugin, written to the CLAP interface in Rust. Built as a static library too.
- `vst3/CMakeLists.txt`: clap-wrapper turns that into a VST3. It links the Rust library into `Slimehedron.vst3`, which
  finds the plugin inside its own file. The CLAP is plumbing; no `.clap` is shipped.

## What it does right now

- Takes notes (VST3 note events; MIDI CC arrives too, nothing listens to it yet).
- Plays each one on the same voice the web app uses (triangle + sub, filter sweep, the 40ms
  pitch settle, the per-note detune).
- Up to 16 notes at once.
- A held key does NOT sustain yet. Each note plays its own short envelope, like a ball hitting a
  wall. Note-off comes with the tank work.

## Tests

    cargo test

The Rust tests load the plugin through the same entry point a host uses, send a note, and check that the sound starts
on the right sample and that its strongest frequency is the note that was played.

`build-vst3.cmd` also runs `target\vst3\Release\slimehedron-vst3-test.exe` (`vst3/test-host.cpp`): a tiny host on
Steinberg's own hosting code that loads the built `.vst3` like a DAW and checks it is self-contained, is an instrument
called Slimehedron, is silent with no notes, starts a note on its exact sample, plays the pitch of the key (A4, C3),
and has no NaN or clip. Sabotaged four ways (wrong pitch, event time ignored, one channel silent, plugin not inside
the file): each goes red.

Steinberg's validator (built from the SDK, `vst3sdk-tools` below) passed 537 / 0 on 2026-12-09:

    git clone --depth 1 --branch v3.8.0_build_66 https://github.com/steinbergmedia/vst3sdk.git target\vst3sdk-full
    cd target\vst3sdk-full && git submodule update --init --depth 1 cmake base pluginterfaces public.sdk && cd ..\..
    cmake -S target\vst3sdk-full -B target\vst3sdk-tools -A x64 -DSMTG_ENABLE_VSTGUI_SUPPORT=OFF -DSMTG_ENABLE_VST3_PLUGIN_EXAMPLES=OFF
    cmake --build target\vst3sdk-tools --config Release --target validator
    target\vst3sdk-tools\bin\Release\validator.exe -e target\vst3\Release\Slimehedron.vst3
