# Native audio engine

The first native implementation uses JUCE 8.0.6 through CMake FetchContent.

## Current scope

- Default audio-device initialization through JUCE AudioDeviceManager.
- Basic-format audio decoding through JUCE AudioFormatManager.
- Two independent AudioTransportSource decks.
- Per-deck gain, equal-power crossfade, and master gain.
- Playback, pause, stop-to-zero, and seek controls.

## Build

From the repository root, with CMake 3.22+, a C++20 compiler, and network access for the first JUCE fetch:

```powershell
cmake -S audio-engine -B build/audio-engine -DCMAKE_BUILD_TYPE=Release
cmake --build build/audio-engine --config Release
```

The first configure downloads the pinned JUCE 8.0.6 source. On Windows, use a Visual Studio 2022 C++ developer environment.

## Integration status and limitations

This is a native library foundation, not yet a complete desktop integration. The Tauri command bridge, file-picker flow, UI state synchronization, metering, device-selection UI, session persistence, and automated audio-device tests are not implemented here. The engine must be built and exercised on the target Windows machine before it can be called verified.

The host application should call `initialiseDefaultOutput()` once, forward UI controls to this class, and call `shutdown()` before destruction. Call file loading and transport controls from the host/control thread, not from a real-time audio callback.
