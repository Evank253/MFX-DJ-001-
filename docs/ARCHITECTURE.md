# MFX-DJ 0.1 Architecture

## System boundary

The audio engine is the authority for real-time playback and mixing. It must continue to function when the UI's optional analysis services or network connectivity are unavailable.

## Components

1. **React UI** — presents two decks, transport controls, channel levels, crossfader, master level, and session actions.
2. **Tauri desktop host** — owns the Windows application window and provides a typed, permission-scoped bridge to native capabilities.
3. **C++/JUCE engine** — owns audio-device lifecycle, file decoding, deck transport, mixing, and output.
4. **Session store** — persists track references and user-editable session state locally. Imported audio is referenced, not silently copied or modified.
5. **Analysis service (later)** — BPM/key/waveform and AI features. It is optional and outside the real-time audio callback.

## Real-time constraints

- Never perform disk I/O, decoding, network requests, or blocking waits in the audio callback.
- Avoid locks and unbounded allocation in the callback.
- Decode and prepare media outside the callback.
- Define explicit ownership and lifetime rules for audio sources.
- Handle missing files and device changes without crashing.
- Keep UI/control communication bounded and thread-safe.

## Initial implementation sequence

1. Establish repository, build conventions, contracts, and desktop shell.
2. Implement JUCE audio-device lifecycle and two independent decks.
3. Implement mixing, crossfader, master gain, and metering.
4. Bridge UI commands to the native engine through Tauri.
5. Add session save/reopen and missing-media recovery.
6. Verify on the target Windows laptop with two distinct audio files.

## Explicit non-goals for 0.1

AI-generated vocals, stem separation, cloud processing, online accounts, controller mapping, plugin hosting, and full DAW production are not prerequisites for the first two-deck acceptance test.
