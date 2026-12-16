# Stable C ABI

JUCE C++ types do not cross the desktop boundary. Rust/Tauri consumers call the versioned C ABI in `include/mfx/AudioEngineC.h`.

- ABI version: `1`; query with `mfx_dj_audio_abi_version()`.
- Create one opaque handle with `mfx_dj_engine_create()`; destroy it exactly once.
- Deck IDs: `0 = A`, `1 = B`.
- Gain values: linear `0.0..=1.0`; crossfader `0 = A`, `0.5 = centre`, `1 = B`.
- File paths are NUL-terminated UTF-8.
- Error buffers are NUL-terminated and truncated to capacity minus one.
- Before status retrieval, set `struct_size = sizeof(mfx_dj_engine_status)`.
- No JUCE object, STL type, exception, or allocated string crosses the ABI.

Call functions from the Tauri command/control side, never from a real-time callback. Serialize calls per engine handle. Shutdown before destroy; destruction also releases resources.

## Limitations

This is the first ABI boundary, not a production-certified interface. The underlying JUCE implementation has not yet been compiled or exercised on Windows. Device-change recovery, concurrent command serialization, status consistency during track replacement, and callback stress testing remain verification work. Pause stops transport without resetting its playhead; stop resets to zero.
