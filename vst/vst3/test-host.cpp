// slimehedron-vst3-test: loads Slimehedron.vst3 the way a DAW does (Steinberg's hosting code), plays notes into it and
// listens to what comes out. Steinberg's validator proves the plumbing; this proves the sound.
//
//   slimehedron-vst3-test <path to Slimehedron.vst3>     exit 0 = every check passed
//
// Checks: the plugin is inside the .vst3 (not a stray .clap found elsewhere); one instrument class named Slimehedron;
// its studio parameters; silence with no notes; a note starts on its own sample plus the latency it reports (the host
// compensates that); its strongest pitch is the key played (A4 and C3); both channels sound; no NaN or clip; and with
// the host's transport playing, the band plays by itself.
#include "public.sdk/source/vst/hosting/module.h"
#include "public.sdk/source/vst/hosting/hostclasses.h"
#include "public.sdk/source/vst/hosting/eventlist.h"
#include "public.sdk/source/vst/hosting/processdata.h"
#include "pluginterfaces/vst/ivstaudioprocessor.h"
#include "pluginterfaces/vst/ivstcomponent.h"
#include "pluginterfaces/vst/ivsteditcontroller.h"
#include "pluginterfaces/gui/iplugview.h"

#include <windows.h>

#include <cmath>
#include <cstdio>
#include <string>
#include <vector>

using namespace Steinberg;
using namespace Steinberg::Vst;

static int fails = 0, passes = 0;
static void check(bool ok, const std::string& what)
{
  std::printf("  %s  %s\n", ok ? "ok  " : "FAIL", what.c_str());
  (ok ? passes : fails)++;
}

static const double SR = 48000.0;
static const int BLOCK = 512;

// Power at one frequency (Goertzel), the same measure the Rust plugin tests use.
static double power(const std::vector<float>& x, size_t from, size_t to, double hz)
{
  double w = 2.0 * 3.14159265358979 * hz / SR, c = 2.0 * std::cos(w), s1 = 0, s2 = 0;
  for (size_t i = from; i < to && i < x.size(); ++i)
  {
    double s0 = x[i] + c * s1 - s2;
    s2 = s1;
    s1 = s0;
  }
  return s1 * s1 + s2 * s2 - c * s1 * s2;
}

// The MIDI key (24..108, the sub an octave down included) whose pitch holds the most power.
static int strongestKey(const std::vector<float>& x, size_t from, size_t to)
{
  int best = -1;
  double bp = -1;
  for (int k = 24; k <= 108; ++k)
  {
    double p = power(x, from, to, 440.0 * std::pow(2.0, (k - 69) / 12.0));
    if (p > bp) { bp = p; best = k; }
  }
  return best;
}

struct Render
{
  std::vector<float> l, r;
};

// One fresh instance per render, so a note cannot leak from one check into the next.
static int g_latency = -1, g_params = -1;
static Render render(VST3::Hosting::PluginFactory& factory, const VST3::UID& cid, int key, int noteAt, int blocks, bool playing = false)
{
  Render out;
  HostApplication host;
  auto comp = factory.createInstance<IComponent>(cid);
  if (!comp || comp->initialize(&host) != kResultOk) return out;
  FUnknownPtr<IAudioProcessor> proc(comp);
  if (!proc) return out;
  ProcessSetup setup{kRealtime, kSample32, BLOCK, SR};
  proc->setupProcessing(setup);
  comp->activateBus(kAudio, kOutput, 0, true);
  comp->activateBus(kEvent, kInput, 0, true);
  comp->setActive(true);
  proc->setProcessing(true);
  g_latency = (int)proc->getLatencySamples();
  {
    FUnknownPtr<IEditController> ec(comp);
    if (ec) g_params = ec->getParameterCount();
  }
  ProcessContext ctx{};

  HostProcessData data;
  data.prepare(*comp, BLOCK, kSample32);
  EventList events;
  for (int b = 0; b < blocks; ++b)
  {
    events.clear();
    int start = b * BLOCK;
    if (key >= 0 && noteAt >= start && noteAt < start + BLOCK)
    {
      Event e{};
      e.busIndex = 0;
      e.type = Event::kNoteOnEvent;
      e.sampleOffset = noteAt - start;
      e.noteOn.channel = 0;
      e.noteOn.pitch = (int16)key;
      e.noteOn.velocity = 0.8f;
      e.noteOn.noteId = -1;
      events.addEvent(e);
    }
    data.numSamples = BLOCK;
    data.inputEvents = &events;
    if (playing)
    {
      ctx.state = ProcessContext::kPlaying | ProcessContext::kTempoValid | ProcessContext::kProjectTimeMusicValid | ProcessContext::kTimeSigValid;
      ctx.tempo = 100.0;
      ctx.timeSigNumerator = 4;
      ctx.timeSigDenominator = 4;
      ctx.sampleRate = SR;
      ctx.projectTimeSamples = start;
      ctx.projectTimeMusic = start / SR * 100.0 / 60.0;
      data.processContext = &ctx;
    }
    else
      data.processContext = nullptr;
    if (proc->process(data) != kResultOk) break;
    if (data.numOutputs < 1 || data.outputs[0].numChannels < 2) break;
    float* L = data.outputs[0].channelBuffers32[0];
    float* R = data.outputs[0].channelBuffers32[1];
    out.l.insert(out.l.end(), L, L + BLOCK);
    out.r.insert(out.r.end(), R, R + BLOCK);
  }
  proc->setProcessing(false);
  comp->setActive(false);
  comp->terminate();
  return out;
}

static double peakAbs(const std::vector<float>& x, size_t from, size_t to)
{
  double m = 0;
  for (size_t i = from; i < to && i < x.size(); ++i) m = std::fmax(m, std::fabs(x[i]));
  return m;
}

int main(int argc, char** argv)
{
  if (argc < 2)
  {
    std::printf("usage: slimehedron-vst3-test <Slimehedron.vst3>\n");
    return 2;
  }
  // The plugin must live inside the .vst3. If clap_entry is missing, clap-wrapper quietly goes looking for a
  // Slimehedron.clap in the CLAP folders and plays THAT (an old build, say): everything below would still pass.
  {
    std::string bin = argv[1];
    DWORD attr = GetFileAttributesA(bin.c_str());
    if (attr != INVALID_FILE_ATTRIBUTES && (attr & FILE_ATTRIBUTE_DIRECTORY))
      bin += "\\Contents\\x86_64-win\\Slimehedron.vst3";
    HMODULE h = LoadLibraryExA(bin.c_str(), nullptr, 0);
    bool inside = h && GetProcAddress(h, "clap_entry");
    check(inside, "the plugin is inside the .vst3 (clap_entry in " + bin + ")");
    if (h) FreeLibrary(h);
  }
  std::string err;
  auto module = VST3::Hosting::Module::create(argv[1], err);
  check(!!module, std::string("the VST3 loads") + (module ? "" : (": " + err)));
  if (!module) return 1;
  auto factory = module->getFactory();

  std::vector<VST3::Hosting::ClassInfo> instruments;
  for (auto& ci : factory.classInfos())
    if (ci.category() == kVstAudioEffectClass) instruments.push_back(ci);
  check(instruments.size() == 1, "one audio class (" + std::to_string(instruments.size()) + ")");
  if (instruments.empty()) return 1;
  auto& ci = instruments[0];
  check(ci.name() == "Slimehedron", "named Slimehedron (" + ci.name() + ")");
  check(ci.vendor() == "FlahMusic" || factory.info().vendor() == "FlahMusic", "vendor FlahMusic");
  check(ci.subCategoriesString().find("Instrument") != std::string::npos,
        "listed as an instrument (" + ci.subCategoriesString() + ")");

  // No notes: nothing comes out.
  auto quiet = render(factory, ci.ID(), -1, 0, 20);
  check(quiet.l.size() == 20u * BLOCK, "20 blocks processed");
  check(peakAbs(quiet.l, 0, quiet.l.size()) == 0.0 && peakAbs(quiet.r, 0, quiet.r.size()) == 0.0,
        "silent with no notes");

  // A4 at sample 1300 (inside the third block, not on its edge).
  const int at = 1300;
  auto a4 = render(factory, ci.ID(), 69, at, 40);
  check(a4.l.size() == 40u * BLOCK, "40 blocks processed");
  if (a4.l.size() == 40u * BLOCK)
  {
    check(peakAbs(a4.l, 0, at) == 0.0, "nothing before the note's sample");
    check(g_latency > 0 && g_latency < 2000, "reports its latency (" + std::to_string(g_latency) + " samples)");
    size_t first = 0;
    while (first < a4.l.size() && std::fabs(a4.l[first]) < 1e-6) ++first;
    check(first + 4 >= (size_t)(at + g_latency) && first <= (size_t)(at + g_latency + 200),
          "sound starts on the note's sample plus the latency (" + std::to_string(first) + ", sent at " + std::to_string(at) + ")");
    double pk = peakAbs(a4.l, 0, a4.l.size());
    check(pk > 0.05, "the note is loud enough to hear (peak " + std::to_string(pk) + ")");
    check(pk < 1.0, "no clip (peak " + std::to_string(pk) + ")");
    bool finite = true;
    for (size_t i = 0; i < a4.l.size(); ++i)
      if (!std::isfinite(a4.l[i]) || !std::isfinite(a4.r[i])) finite = false;
    check(finite, "no NaN or infinity");
    check(peakAbs(a4.r, 0, a4.r.size()) > 0.05, "the right channel sounds too");
    int k = strongestKey(a4.l, first + 2400, first + 2400 + 9600);   // after the 40 ms pitch settle, 200 ms of it
    check(k == 69, "strongest pitch is A4, the key played (got key " + std::to_string(k) + ")");
  }

  auto c3 = render(factory, ci.ID(), 48, 700, 40);
  if (c3.l.size() == 40u * BLOCK)
  {
    int k = strongestKey(c3.l, 700 + g_latency + 2400, 700 + g_latency + 2400 + 9600);
    check(k == 48, "a low C3 too (got key " + std::to_string(k) + ")");
  }
  else
    check(false, "C3 rendered");

  check(g_params >= 60, "studio's controls as parameters (" + std::to_string(g_params) + ")");

  // the host plays: the band, the drums and the tank play by themselves, on its tempo
  auto song = render(factory, ci.ID(), -1, 0, 400, true);
  if (song.l.size() == 400u * BLOCK)
  {
    double pk = std::fmax(peakAbs(song.l, 0, song.l.size()), peakAbs(song.r, 0, song.r.size()));
    check(pk > 0.05 && pk <= 0.8915, "with the transport playing, the band plays (peak " + std::to_string(pk) + ", ceiling 0.891)");
    // the first kick lands on beat 1: sound within the latency + 10 ms of sample 0
    size_t first = 0;
    while (first < song.l.size() && std::fabs(song.l[first]) < 1e-4) ++first;
    check(first <= (size_t)(g_latency + 480), "the first beat sounds at the start (" + std::to_string(first) + ")");
  }
  else
    check(false, "the song rendered");

  // the window, the way a VST3 host opens it: createView("editor"), attached to a real window, messages pumped
  {
    HostApplication host;
    auto comp = factory.createInstance<IComponent>(ci.ID());
    bool okv = false, okattach = false;
    ViewRect r{};
    if (comp && comp->initialize(&host) == kResultOk)
    {
      FUnknownPtr<IEditController> ec(comp);
      if (ec)
      {
        IPlugView* view = ec->createView(ViewType::kEditor);
        okv = view != nullptr;
        if (view)
        {
          check(view->isPlatformTypeSupported(kPlatformTypeHWND) == kResultTrue, "the window runs on Windows (HWND)");
          view->getSize(&r);
          WNDCLASSA wc{};
          wc.lpfnWndProc = DefWindowProcA;
          wc.hInstance = GetModuleHandleA(nullptr);
          wc.lpszClassName = "SlimeVst3Test";
          RegisterClassA(&wc);
          HWND hw = CreateWindowA("SlimeVst3Test", "Slimehedron VST3 test", WS_OVERLAPPEDWINDOW | WS_VISIBLE | WS_CLIPCHILDREN, 60, 60,
                                  r.getWidth() + 16, r.getHeight() + 39, nullptr, nullptr, wc.hInstance, nullptr);
          okattach = view->attached((void*)hw, kPlatformTypeHWND) == kResultOk;
          DWORD t0 = GetTickCount();
          MSG msg;
          while (GetTickCount() - t0 < 3000)
          {
            while (PeekMessageA(&msg, nullptr, 0, 0, PM_REMOVE)) { TranslateMessage(&msg); DispatchMessageA(&msg); }
            Sleep(5);
          }
          check(view->removed() == kResultOk, "the window closes");
          view->release();
          DestroyWindow(hw);
        }
      }
      comp->terminate();
    }
    check(okv, "the plugin has a window (editor view)");
    check(okattach, "the window opens inside the host's window");
    check(r.getWidth() >= 860 && r.getHeight() >= 560, "the window's size (" + std::to_string(r.getWidth()) + "x" + std::to_string(r.getHeight()) + ")");
  }

  std::printf("%d passed, %d failed\n", passes, fails);
  return fails ? 1 : 0;
}
