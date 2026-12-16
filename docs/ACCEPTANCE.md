# MFX-DJ 0.1 Acceptance Criteria

The milestone is complete only when all applicable checks are demonstrated on Windows hardware.

## Two-deck playback

- [ ] Import one supported audio file into Deck A.
- [ ] Import a different supported audio file into Deck B.
- [ ] Play both decks simultaneously.
- [ ] Pause and resume each deck independently.
- [ ] Seek each deck independently.
- [ ] Adjust each deck's gain independently.
- [ ] Crossfade audibly from Deck A to Deck B.
- [ ] Adjust master output level.
- [ ] Display useful channel and master level meters.

## Session persistence

- [ ] Save a session containing both track references and control state.
- [ ] Close and reopen the application.
- [ ] Restore the session and resolve both media references.
- [ ] Report missing media clearly without discarding the session.

## Reliability

- [ ] Handle unsupported or corrupt audio files without crashing.
- [ ] Handle output-device loss/reconnection.
- [ ] Confirm the audio callback does not perform blocking file I/O or network work.
- [ ] Verify stable playback on the target ThinkPad.

## Evidence

Record OS/build, hardware, application commit, audio device, sample rate, buffer size, test media format, test outcome, and known limitations. Do not mark a criterion passed without an observed test result.
