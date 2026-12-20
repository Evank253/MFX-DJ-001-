# MFX-SEC-002A — Native Authorization Broker

Status: **SOURCE IMPLEMENTED; BUILD AND RUNTIME VERIFICATION PENDING**

Branch: `mfx-dj/standalone-release-phase-1`

## Implemented in this change
- The frontend no longer supplies a filesystem path to an audio-load command.
- The native Tauri host opens the operating-system picker.
- Selected regular files are validated, opened, copied from the opened handle into a dedicated app-cache directory, and revalidated after staging.
- Symbolic-link selections and unsupported extensions are rejected.
- The frontend receives a random UUID grant and display name, not a path.
- Grants are one-use, deck-bound, expire after 120 seconds, and can be revoked.
- Grant consumption checks the staged file type and canonical app-cache parent.
- Original user files are not modified.
- Broker unit tests cover valid staging, original preservation, forged/malformed grants, deck binding, one-use behavior, revocation, expiration, unsupported types, and Unix symlinks.
- Native host checks the native ABI version before engine creation and checks the ABI returned in status.
- Relative development DLL lookup is restricted to debug builds.
- JUCE C++ source and C ABI remain unchanged.

## Verification status
No compile, unit-test, desktop runtime, installer, or security test has yet been executed for this change. CI results must be checked before treating this source as operational.

Required follow-up includes Windows reparse-point/race tests, Linux/macOS build checks, picker integration tests, command-level forged-path rejection, cache ACL and lifecycle review, file-size/resource limits, and packaged-app filesystem/network tests.

## Limitations
- The trusted native Rust host still passes an app-managed staged path to the existing path-based C ABI. This removes the untrusted frontend path boundary but does not change the C ABI.
- Staged copies remain while loaded; startup cleanup removes stale broker files on the next launch. Deck unload/replacement cleanup remains future work.
- This is not an OS process sandbox and does not establish complete filesystem isolation.

**Commercial release remains BLOCKED.**
