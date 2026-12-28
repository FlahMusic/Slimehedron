# Seven holes in clap-wrapper v0.9.1 that Slimehedron falls into, closed in the downloaded source before it is compiled
# (cmake -P, run in the wrapper's folder; running it twice changes nothing; a new wrapper version that moved the code stops
# the build here instead of shipping without them). ADR 0024.
#   1. MIDI the plugin sends (CLAP_EVENT_MIDI) was thrown away: nothing Slimehedron played ever reached a DAW's MIDI track.
#   2. a DAW that leaves an extra output unconnected got no sound at all, on any output.
#   3. every extra output was switched on by default; VST3's own rule is that a DAW switches on the ones it wants.
function(swap file old new)
  file(READ "${file}" s)
  string(FIND "${s}" "${new}" done)
  if(NOT done EQUAL -1)
    return()
  endif()
  string(FIND "${s}" "${old}" at)
  if(at EQUAL -1)
    message(FATAL_ERROR "clap-wrapper changed: ${file} has no\n${old}")
  endif()
  string(REPLACE "${old}" "${new}" s "${s}")
  file(WRITE "${file}" "${s}")
endfunction()

swap(src/detail/vst3/process.cpp
[=[
    case CLAP_EVENT_MIDI:
    case CLAP_EVENT_MIDI_SYSEX:
    case CLAP_EVENT_MIDI2:
      return true;]=]
[=[
    case CLAP_EVENT_MIDI:  // slimehedron
    {
      auto m = reinterpret_cast<const clap_event_midi*>(event);
      Steinberg::Vst::Event oe{};
      oe.busIndex = 0;
      oe.sampleOffset = m->header.time;
      const auto status = m->data[0] & 0xF0, channel = m->data[0] & 0x0F;
      bool send = true;
      if (status == 0x90 && m->data[2] > 0)
      {
        oe.type = Steinberg::Vst::Event::kNoteOnEvent;
        oe.noteOn.channel = (int16)channel;
        oe.noteOn.pitch = m->data[1];
        oe.noteOn.velocity = m->data[2] / 127.0f;
        oe.noteOn.noteId = -1;
      }
      else if (status == 0x90 || status == 0x80)
      {
        oe.type = Steinberg::Vst::Event::kNoteOffEvent;
        oe.noteOff.channel = (int16)channel;
        oe.noteOff.pitch = m->data[1];
        oe.noteOff.velocity = m->data[2] / 127.0f;
        oe.noteOff.noteId = -1;
      }
      else if (status == 0xB0 || status == 0xE0)
      {
        oe.type = Steinberg::Vst::Event::kLegacyMIDICCOutEvent;
        oe.midiCCOut.channel = (int8)channel;
        oe.midiCCOut.controlNumber = status == 0xE0 ? (uint8)Steinberg::Vst::kPitchBend : m->data[1];
        oe.midiCCOut.value = (int8)(status == 0xE0 ? m->data[1] : m->data[2]);
        oe.midiCCOut.value2 = (int8)(status == 0xE0 ? m->data[2] : 0);
      }
      else
        send = false;
      if (send && _vstdata && _vstdata->outputEvents) _vstdata->outputEvents->addEvent(oe);
    }
      return true;
    case CLAP_EVENT_MIDI_SYSEX:
    case CLAP_EVENT_MIDI2:
      return true;]=])

swap(src/detail/vst3/process.cpp
[=[
      if (_vstdata->outputs[i].numChannels > 0)
        _output_ports[i].data32 = _vstdata->outputs[i].channelBuffers32;
      else
        doProcess = false;]=]
[=[
      if ((int32)i < _vstdata->numOutputs && _vstdata->outputs[i].numChannels > 0)
        _output_ports[i].data32 = _vstdata->outputs[i].channelBuffers32;
      else if (i > 0)
        _output_ports[i].data32 = nullptr;  // slimehedron: an extra output the DAW left out
      else
        doProcess = false;]=])

swap(src/wrapasvst3.cpp
[=[
    addAudioOutput(name16, spk, bustype, Vst::BusInfo::kDefaultActive);]=]
[=[
    addAudioOutput(name16, spk, bustype, bustype == Vst::BusTypes::kMain ? (int32)Vst::BusInfo::kDefaultActive : 0);]=])

#   4. a DAW that gives its position in beats but no bar line had its position dropped: the band stood on beat 0 for ever.
swap(src/detail/vst3/process.cpp
[=[
        ((_vstdata->processContext->state & Vst::ProcessContext::kBarPositionValid)
             ? CLAP_TRANSPORT_HAS_BEATS_TIMELINE]=]
[=[
        ((_vstdata->processContext->state & Vst::ProcessContext::kProjectTimeMusicValid)
             ? CLAP_TRANSPORT_HAS_BEATS_TIMELINE]=])

#   5. the bar's number was always 0, so the drummer's four-bar phrase began again wherever play was pressed. VST3 sends no
#      number: count the bars from the bar line, or from beat 0 when there is no bar line either.
swap(src/detail/vst3/process.cpp
[=[
      _transport.bar_start = _vstdata->processContext->barPositionMusic * CLAP_BEATTIME_FACTOR;
    }]=]
[=[
      _transport.bar_start = _vstdata->processContext->barPositionMusic * CLAP_BEATTIME_FACTOR;
    }
    if ((_vstdata->processContext->state & Vst::ProcessContext::kProjectTimeMusicValid) && _transport.tsig_num > 0 &&
        _transport.tsig_denom > 0)
    {
      const bool line = (_vstdata->processContext->state & Vst::ProcessContext::kBarPositionValid) != 0;
      const double len = _transport.tsig_num * 4.0 / _transport.tsig_denom;
      const double at = line ? _vstdata->processContext->barPositionMusic : _vstdata->processContext->projectTimeMusic;
      const double bar = line ? std::floor(at / len + 0.5) : std::floor(at / len + 1e-9);
      _transport.bar_number = (int32_t)bar;
      if (!line) _transport.bar_start = doubleToBeatTime(bar * len);
    }]=])
swap(src/detail/vst3/process.cpp [=[#include "process.h"]=] [=[#include "process.h"
#include <cmath>]=])

#   6. a menu's or a switch's default was worked out on another scale than its values, so "reset to default" in a DAW landed on
#      the wrong choice. (The scale itself, one step too many, stays: changing it would move every automation lane already drawn.)
swap(src/detail/vst3/parameter.cpp
[=[
    v.stepCount = steps;
]=]
[=[
    v.stepCount = steps;
    v.defaultNormalizedValue = (info->default_value - info->min_value) / float(steps);
]=])

#   7. a wheel pushed all the way up came in as one step past the top, which reads as all the way DOWN; and it rested at the bottom.
swap(src/detail/vst3/process.cpp
[=[
                auto val = (uint16_t)param->asClapValue(value);
                n.midi.data[0] = 0xE0 | param->channel;  // $Ec]=]
[=[
                auto val = (uint16_t)std::min(16383.0, param->asClapValue(value));
                n.midi.data[0] = 0xE0 | param->channel;  // $Ec]=])
swap(src/detail/vst3/process.cpp
[=[
                n.midi.data[1] = param->controller;
                n.midi.data[2] = param->asClapValue(value);]=]
[=[
                n.midi.data[1] = param->controller;
                n.midi.data[2] = (uint8_t)std::min(127.0, param->asClapValue(value));]=])
swap(src/detail/vst3/parameter.cpp
[=[
    v.stepCount = 16384;
]=]
[=[
    v.stepCount = 16384;
    v.defaultNormalizedValue = 0.5;
]=])
