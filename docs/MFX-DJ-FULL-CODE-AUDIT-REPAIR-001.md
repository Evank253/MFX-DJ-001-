# MFX-DJ Full Code Audit — Repair Pass 001

Status: Source audit performed; selected Rust integration and import-lifecycle defects repaired on an isolated branch.
Audit base: 30618d56e51c905d13d98109a146729810298b7e
Branch: mfx-dj/1.0-core-audio-fixes
ABI: v1 preserved; no C ABI declarations or native exported signatures changed.

## Scope inspected

- Tauri/Rust native host: apps/desktop/src-tauri/src/main.rs
- File authorization broker: apps/desktop/src-tauri/src/file_access.rs
- Native ABI header and implementation
- JUCE engine header and implementation
- React deck/mixer UI and CSS
- Tauri configuration, capabilities, Cargo/npm manifests
- CMake configuration and Windows build workflow
- Acceptance and architecture documentation

## Repairs prepared in this pass

### Rust/Tauri native host
- Centralized all native engine calls behind one mutex-protected state object.
- Prevented repeated initialization from creating a second active engine/device instance.
- Kept the loaded DLL alive for the full native handle lifetime and documented the Send safety invariant.
- Canonicalized the selected DLL path before loading it.
- Kept ABI v1 verification before native engine creation.
- Replaced unbounded CStr::from_ptr reads of native output buffers with bounded buffer decoding.
- Checked the native output-device query result rather than ignoring it.
- Validated native status flags and playback timing values before serializing them to the UI.
- Validated deck IDs, finite seek values, and finite mixer values at the Rust boundary.
- Added per-deck staged-import ownership. A staged file is retained while its deck's native reader uses it, and removed after successful replacement, unload, or engine shutdown.
- Ensured initialization failures release the native engine through RAII.

### File authorization broker
- Added RAII cleanup for partially staged files, including failures during post-copy metadata checks or grant registration.
- Purges expired grants and their staged files when a new grant is issued.
- Removes staged files when a consumed grant fails validation.
- Preserved one-use, deck-bound grants and source-file identity checks.

## Findings still open — not silently treated as fixed

| ID | Finding | Severity | Evidence/status |
|---|---|---:|---|
| AUD-001 | JUCE transport currently has zero read-ahead; decoder reads can execute through the audio callback | Critical | Source-confirmed; runtime impact unmeasured |
| AUD-002 | Deck reader-source pointer and transport status are not proven synchronized against callback/control lifecycle | Critical | Source-confirmed risk; needs concurrency analysis |
| AUD-003 | Seek path has a source-level synchronization concern | High | Source-confirmed risk; runtime impact unverified |
| AUD-004 | File import has no approved maximum file-size/resource policy | High | Confirmed gap; numerical cap requires product decision |
| AUD-005 | Windows cache ACLs and reparse-point protections are not fully verified | High | Unverified |
| AUD-006 | Native file authorization does not preserve the authorized file handle through JUCE's path reopen | High | Confirmed architecture gap |
| AUD-007 | Real-time callback diagnostics and underrun counters are absent | High | Confirmed observability gap |
| AUD-008 | Audio-device selection and robust reconnection are absent/unverified | High | Source audit gap |
| AUD-009 | WAV/AIFF/FLAC/OGG/MP3 effective compiled codec support is not runtime-tested | High | Build configuration only; runtime unverified |
| AUD-010 | UI waveform and meters remain decorative/static | Medium | Source-confirmed |
| AUD-011 | Session persistence controls remain disabled | High | Source-confirmed |
| AUD-012 | File picker uses a blocking picker call from an async Tauri command | Medium | Source-confirmed; UI responsiveness should be tested |
| AUD-013 | React seek slider sends native seek requests on every input event | Medium | Source-confirmed; may create excessive control traffic |
| AUD-014 | React deck gain/crossfader/master controls update local UI before native success and do not consistently roll back on error | Medium | Source-confirmed |
| AUD-015 | Windows workflow does not run native ABI playback/codec/runtime tests | High | Workflow-confirmed |

## Native engine review

The C ABI v1 header and existing exported functions were left unchanged. The native engine has important issues that should not be fixed by an unmeasured rewrite:
1. AudioTransportSource::getNextAudioBlock reaches the underlying reader in the current zero-read-ahead setup.
2. AudioEngine::status() reads readerSource and transport state while load/unload may change those objects; source-level synchronization is not established.
3. Seeking and lifecycle operations need a dedicated concurrency review.
4. The current scratch buffers avoid callback-side resizing, but they are not per-deck decoded-audio ring buffers.
5. JUCE background read-ahead is not automatically lock-free; compare it empirically with a bounded per-deck streaming design.

No native callback architecture change was made in this pass because that change requires measured A/B/C evidence and dedicated stress testing.

## Verification boundary

This pass is a source-level repair with successful Windows CI build verification, but not runtime playback certification. GitHub Actions run 17 completed successfully on Windows 2022. The changes passed:
- cargo fmt --check
- cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml
- npm ci and npm run build
- Windows CMake/JUCE build and installer generation
- ABI v1 compatibility checks
- Native import/load/unload/replacement tests
- Two-deck hardware playback and audio capture tests (still pending; CI did not attach a physical audio device or verify audible playback)

### CI evidence — run 17

- Run ID: 50640931111
- Commit: f9c074635f653e92b87b7b91def8b7704f237bc0
- Overall result: SUCCESS
- JUCE CMake configuration: PASS
- Native audio DLL build and existence check: PASS
- React/TypeScript production build: PASS
- Rust/Tauri compilation through cargo test: PASS
- File authorization regression tests: 6 passed, 0 failed
- Windows NSIS installer: generated
- Windows MSI installer: generated
- Installer checksum verification: PASS
- Artifact ID: 17372726293
- Artifact SHA-256: 5827ef3f54fb8133a6ae501a17417f43d673db6fefb2bacd88e24ef7fc55895a
- MSI SHA-256: 925ea92949896dd0a8fd69cd3619f7d86afbe6996bb99d24498e26186202434b
- NSIS SHA-256: 50ec6e54f767a122e5fe1afb8e38c0c6002cb4a0de810c3085b3a584d9f73bb0

The CI run proves that the revised code compiles and that the existing six file-authorization tests pass. It does not prove actual audio playback, two-deck synchronization, callback deadlines, device recovery, codec correctness, or sustained runtime stability.

## Preservation

- The original preservation commit is unchanged.
- Changes are isolated to mfx-dj/1.0-core-audio-fixes.
- No ABI v1 symbols, signatures, structures, or calling conventions were changed.
- No merge to the release branch is performed by this audit.
