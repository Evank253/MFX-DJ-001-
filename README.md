# MFX-DJ 0.1

MFX-DJ is an independent Windows-first DJ and music-production application. This repository is the active implementation workspace for the software.

## Current milestone: 0.1 — Two-deck foundation

The first acceptance target is two independent audio decks playing simultaneously, with per-deck transport and gain, a crossfader, master output, and session persistence.

### Planned architecture

- **Desktop shell/UI:** Tauri 2 + React + TypeScript.
- **Audio engine:** C++ with JUCE; audio processing remains independent of AI and network services.
- **Session/library data:** SQLite, introduced with the session implementation.
- **Analysis services:** Python, introduced later and never required for ordinary playback.

### Repository layout

- `apps/desktop/` — desktop UI and Tauri shell.
- `audio-engine/` — native real-time audio engine.
- `packages/contracts/` — versioned messages and data contracts.
- `packages/session/` — session persistence.
- `services/analysis/` — optional analysis/AI services.
- `tests/` — automated tests.
- `docs/` — architecture and development notes.
- `preservation/` — source lineage, manifests, and integrity records.

## Development status

This is the initial source foundation, not a completed or tested DJ application. The first commit establishes the project layout and frontend shell. Native audio playback, Tauri integration, session persistence, and hardware testing remain implementation tasks.

## Build prerequisites

- Windows 11
- Node.js LTS and npm
- Rust stable toolchain
- Visual Studio 2022 Build Tools with the C++ desktop workload
- CMake 3.22 or newer

JUCE will be pinned and configured through CMake when the native engine implementation is added.

## Preservation boundary

The original `Evank253/MFX-DJ-` repository is a separate source of historical material and is not modified by this project. Existing schemas or code may only be incorporated as separately reviewed derivatives with recorded provenance. No branch merge or source overwrite is part of this foundation.

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), [docs/ACCEPTANCE.md](docs/ACCEPTANCE.md), and [preservation/INITIAL-MANIFEST.md](preservation/INITIAL-MANIFEST.md).
