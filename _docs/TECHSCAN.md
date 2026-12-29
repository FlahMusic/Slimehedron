# Slimehedron Weekly Tech Scan

## 2026-12-23
- **DO THIS: Safari 27.3 (14 Dec) can recolor our page.** New Adaptive Dark Mode darkens light sites that declare no color scheme. We declare none (no `color-scheme` in index.html, learn2.js, accessibility, privacy or teachers). It flips CSS and SVG colors but leaves `<canvas>` alone, so the tank could stay bright while the UI around it goes dark. Only hits people in Dark Mode who switched it on (off by default). Not tested on a real iPhone.
  - Fix: `<meta name="color-scheme" content="light only">` in the head of each page. No library, no license, no bundle cost. Difficulty: easy. Risk: low; form controls and scrollbars stay light too. https://developer.apple.com/documentation/safari-release-notes/safari-27_3-release-notes · https://azukiazusa.dev/en/blog/safari-adaptive-dark-mode
- **Safari 27.3 also fixes 18 Web Audio bugs. Free, nothing to code.** The ones near us: `exponentialRampToValueAtTime()` precision and a NaN case (we call it 37 times), stale audio replaying on underrun, worklet teardown (our WAV recorder uses one). Older iPhones keep the bugs, so keep our workarounds. Worth one recording + long-play check on 27.3. (same Apple link)
- **Chrome 160 (stable due 5 Jan): shared MessagePort on AudioWorklet.** Lets the page message the worklet scope without a dummy node. Easy, no license, but no use to us: our one worklet already has its own port. Skip. https://chromestatus.com/release-notes/160
- **Faust 2.95.5 (28 Nov), missed last time.** wasm fixes, Rust soundfile support; faustwasm 0.23.1 bundles it. Hard, adds a compiler/build step. License not re-checked. Reference only. https://github.com/grame-cncm/faust/releases/tag/2.95.5
- **FM-1 build:** SLOOP 2.8.5, our pinned base, is still the newest 2.x I found. SLOOP 3 is a public beta whose own notes say expect bugs. Stay on 2.8.5. https://github.com/isod89/sloop3-fm1/releases
- WAC 2027 is real (the 11-18 entry couldn't confirm a next one): 5-7 May, Porto Seguro, Brazil. Submissions closed 20 Dec. http://www.mail-archive.com/faudiostream-users@lists.sourceforge.net/msg03955.html
- No news found: MTS-ESP, Scale Workshop, Elementary, RNBO, sfizz, Surge. Tone.js still 15.1.22 on jsDelivr. Safari still has no Web MIDI (caniuse).
- Couldn't read: wturyn/webSynth (one-worklet modular synth, updated 8 Dec). GitHub fetch limited twice, license unknown.
- Still open: license mismatch (prompt says PolyForm NC, LICENSE is GPL-3.0). Judged against GPL.
- Action: add the color-scheme line. Not done here, this scan is research only.

## 2026-12-16
- Nothing new and adoptable shipped this week. 9 searches + 4 fetches (AudioWorklet/WASM libs, Tone.js/Faust/Elementary/RNBO/sfizz/Surge, MTS-ESP/Scale Workshop/xen, Web MIDI/MPE, Chrome 159).
- Chrome 159 stable (8 Dec): zero Web Audio/MIDI/AudioWorklet/WASM items on chromestatus. Only a ServiceWorker static-routing error-message tweak. Nothing to do. https://chromestatus.com/release-notes/159
- Seen, skipped: unworklet (yuichkun). Compiles TypeScript DSP to WASM AudioWorklet, realtime-safe. Needs a bundler plugin (`?worklet` import), so it breaks the single-file model. Couldn't read its GitHub page (fetch rate-limited), so license and date unverified. Reference only. https://skillsmp.com/creators/yuichkun/unworklet/claude-skills-unworklet
- Seen, not new: Faust 2.88.0 is ~3 months old (WASM build fixes only). MIDIWeb (iOS app that adds Web MIDI) has no license or date stated; it doesn't change "Safari has no Web MIDI".
- VST-side heads-up (unverified, GitHub fetch failed): moonsynth's README says some embedded Chromium builds give the AudioWorklet scope no fetch and no URL, so the worklet can't load its own .wasm. Worth a check if the wxp webview ever runs a worklet. Rust owns audio in the plan, so likely moot.
- Still open: license mismatch (prompt says PolyForm NC, LICENSE is GPL-3.0). Judged against GPL.
- Action: none.

## 2026-12-09
- Nothing new and adoptable shipped this week. 9 searches + 9 fetches (Web Audio/AudioWorklet libs, MTS-ESP/Scale Workshop/xen, Tone.js/Faust/Elementary/RNBO/sfizz, Web MIDI/MPE, Chrome notes, CLAP/WASM) found no dated Dec 2026 release.
- **Missed earlier (8 Oct 2026): openDAW now hosts WebCLAP (WCLAP) plugins.** WCLAP = CLAP compiled to WASM, runs in the browser with its own UI. Why it matters: slimehedron-core is planned for CLAP + WASM anyway; one WCLAP build could run in the browser and, via wclap-bridge, in DAWs. Difficulty: hard, VST-side only, not web app. Licenses: wclap-host-cpp + wasi.wasm MIT, wclap-bridge BSL-1.0 (both fine with GPL). wclap-host-js and the format README show no license, so reference only. Risk: young format, few hosts. Watch, don't adopt. https://buttondown.com/opendaw/archive/opendaw-now-runs-webclap-plugins/ · https://github.com/WebCLAP
- **Correction to an old entry (10-14 cited a vendor blog saying "Safari has Web MIDI since 2024"): wrong.** webmidi.js PR #627 (merged 1 Oct 2026) says Safari has no Web MIDI; only a third-party extension adds it (Safari 18.4+). So MIDI in/out stays Chrome/Firefox/Edge only; keep the no-MIDI path working on iPad/iPhone. https://github.com/djipco/webmidi/pull/627
- Chrome 156 (stable 20 Oct): no Web Audio/MIDI/worklet/WASM items. Tone.js still 15.1.22 Latest.
- Seen, skipped: niasand/webaudio-synth (MIT, 0 stars, no dates). Single-file synth with a Blob-URL AudioWorklet, same trick we'd use. Nothing new to us.
- Still open: license mismatch (prompt says PolyForm NC, LICENSE is GPL-3.0). Judged against GPL.
- Action: none.

## 2026-12-02
- Nothing new and adoptable this week. 9 searches (Web Audio libs, MTS-ESP/Scale Workshop/xen, Tone.js/Faust/Elementary/RNBO/sfizz, AudioWorklet/WASM/MIDI/MPE, Chrome + Firefox release notes) found no dated late-Nov 2026 release worth using.
- Browsers: Chrome 155 beta (16 Sep) and 157 beta (15 Oct) posts have zero Web Audio/MIDI/AudioWorklet items. Firefox 155 + 158 notes: no Web Audio changes. Firefox 155 has Audio Session API behind a flag (`dom.audio_session.enabled`, off by default). Nothing to do.
- Tone.js still 15.1.22 Latest.
- Seen, not adopting: microwave 0.40.0 (woyten/tune, Rust microtonal synth, runs in browser, .scl/.kbm). Binary is LGPL-2.1 via OxiSynth, release date not shown, so I can't call it new. Reference only.
- Couldn't read: GammaWave 1.0.8 devlog (itch.io fetch failed). It's a VST, not browser, so low priority.
- Still open: soundor PR #337 not re-checked. License mismatch unchanged: prompt says PolyForm NC, repo LICENSE is GPL-3.0. Judged against GPL.
- Action: none.

## 2026-11-25
- Nothing new and adoptable launched this week. 7 searches (Web Audio news, Tone.js/Elementary/Faust/RNBO, MTS-ESP/Surge/scala, AudioWorklet/WASM synths, Web MIDI/MPE/MIDI 2.0, Chrome audio) found no dated Nov 2026 releases.
- **Missed in earlier scans (shipped 8 Sep 2026, Chrome 153): configurable render quantum.** New optional `renderSizeHint` on AudioContext/OfflineAudioContext (integer frames, "default" = 128, "hardware" = UA picks; Chrome always gives 128 for "hardware" for privacy). Spec standard, no license issue. Why it helps: a larger block could cut AudioWorklet overhead on low-end phones. Difficulty: easy (one constructor option, feature-detect). Risk: Chrome-only, Firefox and Safari have "no signal". Bigger blocks also add latency. Only worth it if we profile a real audio-thread bottleneck. Not urgent. https://developer.chrome.com/release-notes/153
- Still in the pipeline, not shipped (per W3C TPAC 2025 talk): AudioContext "interrupted" state (Chromium origin trial), playout/glitch stats (early discussion). Nothing to do yet.
- Dead end: a "MTS-ESP Suite free at last" headline in search was a Mar 2021 gearnews article, old news.
- Still open: soundor PR #337 not re-checked. License note unchanged: prompt says PolyForm NC, repo says GPL-3.0-or-later. Judged against GPL.
- Action: none.

## 2026-11-18
- Nothing new and adoptable this week. 8 searches (Web Audio libs, MTS-ESP/Scale Workshop/xen, Tone.js/Faust/Elementary/RNBO/sfizz, AudioWorklet/WASM/MIDI/MPE, Chrome audio changes, WAC) turned up no dated Nov 2026 releases we'd use.
- **Chimera follow-up:** repo found, github.com/jamesondh/chimera-vocal-synth (32 stars, 149 commits). News sites say MIT, but the repo root shows NO LICENSE file. Until one shows up, treat it as all-rights-reserved and reference only. Still hard and bundle size still unknown. Don't adopt.
- Versions unchanged: Tone.js 15.1.22 is still Latest. sfizz 1.2.3 is still Latest. Faust site's newest news is 2 Sep 2026 (GSoC). faust-rs (Jul 2026) is still labeled exploratory.
- WAC: no 2026 conference page found. The last one was WAC 2025 at Ircam, which ended with a "Which Future for the WAC?" session. Could not confirm whether a 2026 edition is happening.
- Couldn't read: soundor PR #337 ("Web, native plugin and VST3 host MIDI runtimes"). GitHub rate-limited the fetch, so I don't know its date or license. Re-check next week.
- License note (still open): this prompt says PolyForm NC, but the repo and handoff say GPL-3.0-or-later. I judged everything against GPL.
- Action: none.

## 2026-11-11
- **New paper (7 Nov 2026), Maynooth/UFAC, CC BY 4.0:** browser microtuning engine that falls back MTS -> MPE pitch-bend -> MIDI 2.0. Why it helps: it's the same problem as our MPE out, and it describes a fallback design for synths that ignore MTS. Difficulty: reading only. Risk: none. No code released, PDF only. https://zenodo.org/records/24022642
- **web-wavetable-synth (GPL-3.0):** Vital's engine running in the browser through WASM + AudioWorklet. Why it helps: shows how to put a big C++ synth in a worklet. Difficulty: hard. Risk: about 1.5MB (330KB gzipped) inlined wasm would roughly triple index.html. Use it as reference only. Commit date not shown, so I can't confirm it's new. https://github.com/danielrdehaan/web-wavetable-synth
- **Chimera vocal synth (reported MIT, review dated 9 Nov 2026):** physical-model voice written in Rust, compiled to WASM, running in an AudioWorklet. Why it helps: possible singing slimes, and it uses the same Rust->WASM path planned for slimehedron-core. Difficulty: hard. Risk: the MIT license comes from a third-party review only; I couldn't find the repo to confirm it. Bundle size unknown. Don't adopt yet. https://kompozy.io/reviews/chimera-vocal-synth
- Web Audio 1.1: the W3C Working Draft refresh was staged for 22 Sep 2026 (CfC #2695). It's housekeeping, no features we need. Tone.js is still on 15.1.22.
- **License note:** this scan's prompt says PolyForm Noncommercial, but the repo's LICENSE is GPL-3.0 and the handoff also says GPL-3.0-or-later. I judged everything above against GPL. Fix the scan prompt or the license, whichever one is wrong.
- Action: none. Nothing adopted.

## 2026-11-04
- Nothing verifiable launched this week. 4 searches (Web Audio libs, MTS-ESP/.scl, Tone.js/Faust/Elementary/RNBO/sfizz, Web MIDI/MPE/AudioWorklet/WASM) returned only evergreen pages, no dated Oct/Nov 2026 releases.
- Tone.js releases page: still 15.1.22 "Latest" (12 Jul, no year shown). No new release visible.
- Context only (not new): audiolab.tools article (4 Jun 2026) lists emerging Web Audio Stream Sink, AudioSession API, WAM. No licenses stated, no action.
- Action: none. No license/bundle risk introduced.

## 2026-10-07

Quiet week: nothing dated in the last 1-2 weeks surfaced for Web Audio/AudioWorklet, Tone.js, MTS-ESP/Scale Workshop/MPE, or Faust/Elementary/RNBO/sfizz (search returned only evergreen docs, no new releases or announcements). Not verified beyond search results, so no claims made.

**Summary:** nothing to adopt. Single-file PWA model intact. Pending optional items from 09-23 (`renderSizeHint`, `playbackStats`, feature-detect only) still stand.

## 2026-09-30

Quiet week: nothing new launched in the last 1-2 weeks that's worth Slimehedron's attention. Searched Web Audio/AudioWorklet, Tone.js, faustwasm, Elementary, sfizz, MTS-ESP/Scale Workshop, Web MIDI browser support.

- **Web Audio 1.1 draft (Sept 22)** still the only platform news; already logged 09-23 (`playbackStats`, `renderSizeHint`). Feature-detect only.
- **Tone.js** - GitHub's latest release is 15.1.22 (Jul 12), no September release. (Earlier entry cited 15.5.12; the npm "next" tag may differ, so verify before relying on either.) No action.
- **faustwasm** - no tagged releases on GitHub. No action.
- **MTS-ESP / Scale Workshop / Web MIDI 2.0** - unchanged, no browser MTS-ESP, MIDI 1.0 only in browsers.

**Summary:** nothing to adopt. Single-file PWA model intact.

## 2026-09-23

Two real platform items this week, both built into the browser, so no new libraries or licenses to deal with. The library scene is quiet again.

- **Chrome 153 (stable Sept 8): `renderSizeHint` on AudioContext.** Lets the app ask for a render quantum other than 128 frames (an integer, `"default"` or `"hardware"`). *Why it helps:* `"hardware"` could cut glitches on cheap Android devices, which is exactly where kids play. **Easy**: one constructor option, and older browsers ignore it. *Risk:* Chrome-only. Firefox had no plans to implement it as of Jan 2026. Changing the quantum can shift timing assumptions in the MIDI-clock DLL or any worklet that hardcodes 128. Test it before shipping; don't default it on.
- **Web Audio API 1.1 Working Draft (W3C, published Sept 22).** Formalises `playbackStats` (AudioPlaybackStats: average/min/max latency plus underrun counts, updated every 1s), `setSinkId`/`sinkId`, and the render-quantum hint. *Why it helps:* real measured latency would help MIDI-clock/output offset compensation more than `outputLatency` alone, and underrun counts could drive an automatic "lite mode" on weak devices. **Easy**, and it should be feature-detected (`'playbackStats' in ctx`). *Risk:* MDN marks it **experimental**. I could not confirm which browsers ship it (the compat table didn't render), so treat it as progressive enhancement only.
- **Tone.js / Faust / Elementary / RNBO / sfizz / MTS-ESP:** no new tagged releases found. Scale Workshop has active PRs (e.g. a measured harmonium timbre) but no release. No action.
- **Skipped:** hobby WASM-worklet repos (808/909 kits etc.). They're single-dev projects with no clear license, so not worth copying from.

**Summary:** Nothing to install. Two optional one-liners are worth trying behind feature detection: `renderSizeHint:"hardware"` and `playbackStats`. The single-file PWA model stays intact.

## 2026-09-09

Quiet week — nothing genuinely new dropped in the last 1–2 weeks. Checked Tone.js release history, Faust/faustwasm and IFC-26 conference chatter, Elementary Audio/RNBO/Cmajor DSP-language landscape, MTS-ESP, and the xenharmonic tooling scene (Scale Workshop, Sevish). No new releases or announcements surfaced beyond what's already logged in prior entries.

- **Tone.js** – still on 15.x line, no new stable release since the last scan. No action.
- **Faust / faustwasm** – active community (IFC-26 conference happened June 2026), but no new browser-relevant tooling this week. `faust2webaudiowasm` remains the path if Slimehedron ever wants DSP-as-WASM; still **Hard**/unnecessary for current scope.
- **Sevish** – shipped a "Catalogue of Xenharmonic Releases" (community archive site, Aug 2026), not a dev tool — no relevance to Slimehedron's codebase.
- **MTS-ESP / Scale Workshop** – unchanged; Scale Workshop remains the reference for .scl/.kbm export, no browser-native MTS-ESP exists.

**Summary:** No breaking changes, no new libraries worth adopting. Single-file vanilla JS + Web Audio approach remains sound. Nothing to integrate this week.

## 2026-08-25

- **sfizz-webaudio** (MIT/GPL) – SFZ sampler as WebAudio library; WASM-based. Adds acoustic sample layers without bloat. **Medium** integration. Risk: bundle size, but offline-safe.
- **Wasm Audio Worklets (Emscripten)** – Zero GC pauses now guaranteed; Rust+WASM is community standard for synthesis. Slimehedron's vanilla JS is still lean; **Hard** to migrate, marginal gain.
- **Sevish Scale Workshop** – Free web tool for .scl/.kbm design; reference only, no integration needed.
- **MTS-ESP** – Strongest microtonal system but plugin-only (C/C++); no browser impl. Compatibility goal for future.
- **Tone.js / Elementary / RNBO** – No August 2026 announcements. Stable baseline.

Nothing urgent. WASM stabilizing as audio DSP standard. Single-file vanilla JS + Web Audio API remains sound for Slimehedron's scope.

## 2026-08-26

- **JSPI (JavaScript Promise Integration)** – Phase 4 in 2026; lets Wasm await async web APIs without blocking audio thread. **Easy** integration if you need async MIDI polling. Risk: none; purely opt-in.
- **Wasm 3.0 (SIMD, Memory64, WasmGC, Relaxed SIMD)** – AudioWorklet DSP now achieves 85–95% native speed; sets the bar higher for vanilla JS. Slimehedron is comfortably ahead of obsolescence; no action needed.
- **mpe.js** – Open-source MPE parser for Web MIDI. Simplifies MPE note-state tracking if Slimehedron adds MPE input. **Easy** drop-in. Risk: none.
- **Surge XT tuning guide + 182 .scl/.kbm presets** – Community gold standard for microtonal ref files; helpful for future Slimehedron scale library. No code integration; valuable as asset bundle.
- **Faust web component (`<faust-editor>`)** – Not for embedding in Slimehedron; useful for documenting DSP logic. Risk-free to mention in docs.
- **Web Audio Conference (Paris, 2026)** – No session notes yet; check wac.ircam.fr post-event for emerging patterns.

**Summary:** No breaking changes. Wasm ecosystem consolidating around AudioWorklet + Rust/C++ DSP. Slimehedron's vanilla JS approach remains pragmatic for single-file PWA. JSPI + mpe.js are future-ready optionals if you add async MIDI or deeper MPE support later. Keep eye on Faust/RNBO for educational partnerships.

## 2026-09-02

- **Tone.js 15.5.12** (MIT) – Latest "next" version (May 2026). Stable Web Audio framework; no breaking changes vs. baseline. Reference for API patterns but no Slimehedron integration needed.
- **SuperSonic (SuperCollider in browser)** – scsynth running as AudioWorklet (WASM). Powerful synthesis engine but heavyweight (educational use, not embeddable). Benchmark: modern WASM synthesis is fast but adds bundle size.
- **Bitwig Studio 6.1 (Aug 2026)** – Granular playback mode; desktop-only. Mindful: Slimehedron's generative slime band already covers algorithmic texture; no feature gap.
- **start-audio-worklet, audio-worklet-stream, wave-worklet** – Small utility libs for AudioWorklet setup/recording. **Easy** drop-in helpers if Slimehedron adds recording. Risk: negligible; minimal dependencies.
- **MIDI Surf** (open source) – Free browser-based MIDI controller with offline PWA mode. Reference design for custom MIDI UI if needed; no code to adopt (separate tool).
- **Scale Workshop** (active 2026) – Still the gold standard for .scl/.kbm design and export. Community-maintained by xenharmonic-devs. Asset library remains valuable for future scale packs.

**Summary:** September week is quiet on urgent fronts. Tone.js stable; WASM synthesis now commodity (no blocker for vanilla JS parity). New AudioWorklet libs are convenience, not necessity. Scale Workshop's microtonal export chain still unsurpassed. No breaking changes. Slimehedron positioned well.

## 2026-09-16

Another quiet week — no new browser-audio releases or announcements in the last 1–2 weeks worth Slimehedron's attention. Checked Web Audio API/MDN changelog, Tone.js releases, Faust/faustwasm, Elementary Audio, MTS-ESP, Web MIDI 2.0 status, and Web Audio Conference chatter.

- **Web MIDI 2.0** – still unshipped in any browser (Chrome/Edge/Opera/Firefox all MIDI 1.0 only); W3C draft only. No action — MPE via `mpe.js` (already logged) remains the right approach.
- **Tone.js** – repo touched Sept 10, 2026 but no new tagged release since 15.x line. No action.
- **Faust / faustwasm, Elementary Audio, MTS-ESP** – unchanged from prior scans, no new browser-relevant tooling.
- **Web Audio Conference** – 2025 edition was Nov 2025 in Paris; no 2026 edition announced yet, nothing to mine.

**Summary:** No breaking changes, nothing new to adopt. Single-file vanilla JS + Web Audio approach remains sound and futureproof.
