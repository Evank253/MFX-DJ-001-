# MFX-DJ Security, Privacy & Isolation Standard

**Status:** Mandatory engineering and release policy  
**Applies to:** MFX-DJ desktop, mobile, PWA, installers, updates, AI integrations, build pipelines, and commercial distributions  
**Initial policy version:** 1.0  
**Implementation status:** Requirements adopted; compliance is not yet demonstrated

## 1. Release-blocking rule

No MFX-DJ build may be represented as privacy-cleared, secure, or commercially release-ready until the applicable controls and release gates in this document have been implemented and independently verified against the packaged product.

A successful compile, installer build, source review, or checksum is not proof of runtime isolation or security.

## 2. Security objectives

MFX-DJ must be a self-contained, local-first product. It must not access, collect, expose, or transmit unrelated user files, projects, credentials, or application data. It must not rely on the developer's machine, repositories, credentials, or private development environment at runtime.

The product must follow least privilege, explicit user intent, data minimization, secure defaults, and fail-closed behavior.

## 3. Filesystem and import boundaries

1. Do not recursively scan drives, home directories, removable media, or common personal folders automatically.
2. File import must begin with an explicit user action and a native platform picker or equivalent authorized mechanism.
3. The native layer must independently validate import authorization. It must not trust an arbitrary path supplied by frontend code.
4. Prefer scoped file handles or application-managed copies over accepting unrestricted absolute paths.
5. If a platform requires a path, bind it to a validated user selection, canonicalize it, reject traversal and unsupported locations, and revalidate immediately before opening. Avoid time-of-check/time-of-use gaps.
6. Access only the selected file and the minimum required metadata. Do not silently enumerate neighboring folders.
7. Store application state, caches, logs, models, and exports in documented, app-specific directories. Never use unrelated project folders as storage.
8. Do not delete, modify, or reorganize original imported media. Any derived output must be created separately and clearly identified.
9. Uninstall must not remove user-created music, exports, or files outside explicitly documented application-managed locations.
10. Any broader folder/library access must be a separate, explicit opt-in with a clear scope and revocation path.

**Important implementation distinction:** Tauri capability declarations and frontend picker controls do not, by themselves, sandbox arbitrary Rust/native code. The native bridge and operating-system packaging/security controls must enforce the boundary. Do not claim OS-level isolation unless it is actually enabled and tested on that platform.

## 4. Project, developer-environment, and customer isolation

The distributed product must not contain or access:
- Developer source repositories, unrelated projects, research archives, or private working files.
- Git credentials, SSH keys, personal access tokens, signing credentials, cloud credentials, or development environment variables.
- Build caches, CI workspaces, test fixtures containing private data, or machine-specific absolute paths.
- Other customers' data or another installation's private application state.

Build pipelines must use least-privilege tokens, read-only permissions wherever possible, protected signing secrets, and isolated ephemeral runners. Secrets must never be embedded in frontend bundles, binaries, installers, logs, crash reports, or source maps.

Release artifacts must be inspected for credentials, private paths, repository metadata, test data, and unintended files before publication.

## 5. Customer privacy and network behavior

1. Core DJ and music-production functions must work locally wherever technically feasible. A cloud account must not be mandatory for core local use.
2. No undisclosed telemetry, advertising identifiers, analytics, crash uploads, or background network transfers.
3. Maintain a documented inventory of every network destination, purpose, data category, and activation condition.
4. Default to no optional data sharing. Obtain informed, specific consent before sending user content or personal data to an online service.
5. AI/cloud features must disclose what is transmitted, to whom, why, and whether audio, stems, prompts, metadata, or project files leave the device.
6. Never upload imported music, recordings, stems, playlists, or project files without an explicit user action and confirmation describing the transfer.
7. Provide local-only alternatives where feasible and clearly indicate when a feature requires a network connection.
8. Do not collect more diagnostics than necessary. Redact tokens, personal paths, filenames, and media metadata from diagnostics by default.
9. Document retention, deletion, and any third-party processing before enabling a remote service.
10. Network access must be denied by default for optional modules until their destinations and behavior are reviewed and disclosed.

## 6. Permissions and platform isolation

Use the narrowest available permissions on each platform. Review Tauri capabilities, native APIs, OS entitlements, Android manifest permissions, iOS privacy declarations, and PWA browser permissions separately.

For desktop distributions, evaluate and implement platform-appropriate OS-level confinement where practical. A normal desktop process may inherit the logged-in user's file permissions; application-level path checks alone do not create a security sandbox. Document residual limitations honestly.

No permission may be requested merely for convenience. Explain each permission at the point it is needed.

## 7. Secure engineering and supply chain

Before release:
- Pin third-party CI actions to verified full commit SHAs.
- Pin and review dependencies; monitor advisories and remove unused packages.
- Run dependency vulnerability scanning and license-policy checks.
- Generate an SBOM for each release artifact.
- Scan source and build outputs for secrets and private material.
- Sign release artifacts using protected signing infrastructure.
- Verify update signatures and integrity before installation.
- Publish SHA-256 checksums and provenance/build records.
- Keep release workflows least-privileged and separate from development credentials.
- Test clean install, upgrade, rollback where supported, and uninstall behavior.
- Maintain a vulnerability reporting and response process.

Reproducible builds should be pursued where practical. If a build is not reproducible, publish enough provenance to identify the source revision, toolchain, dependencies, and build workflow.

## 8. Mandatory verification gates

A release candidate must pass all applicable tests against the actual packaged application, in a clean test environment:

| Gate | Required evidence |
|---|---|
| Filesystem boundary | Tests show no silent drive/home-folder scan; imports are limited to explicitly authorized files or folders |
| Native bridge authorization | Arbitrary frontend-supplied paths are rejected unless backed by a valid user selection/grant |
| Project isolation | Canary files in unrelated project/research directories are not read or modified |
| Secret hygiene | Source, bundle, installer, logs, and packaged resources contain no credentials or private development material |
| Network egress | Captured traffic matches the published endpoint inventory; no undisclosed transfers occur |
| Media privacy | Imported audio and project content remain local unless the user explicitly approves a disclosed transfer |
| Customer data separation | Separate test accounts/profiles cannot read each other's app data |
| Update integrity | Modified, unsigned, or invalidly signed updates are rejected |
| Install/uninstall | Install and uninstall leave unrelated user files untouched |
| Permission review | Requested permissions match documented features and are least-privilege |
| Supply chain | SBOM, vulnerability report, license report, checksums, and provenance are retained |
| Regression | Security tests run on every release candidate and relevant permission/network changes |

Evidence must identify the tested artifact hash, platform, OS version, test procedure, result, and date. A failed or untested gate blocks release.

## 9. Release evidence and claims

Maintain a versioned security release record containing:
- Source commit and artifact SHA-256.
- Platform, architecture, OS version, and build toolchain.
- SBOM and dependency/license/vulnerability reports.
- Permission and network endpoint inventories.
- Test results and unresolved findings.
- Signing and update-verification results.
- Known limitations and remediation status.

Do not use terms such as "fully secure", "sandboxed", "cannot access", or "certified" unless the exact claim is supported by platform-specific evidence.

## 10. Current known implementation follow-up

The current desktop Rust command `audio_load_file` accepts a path string from the frontend. The current picker UI is a useful user-intent control, but the native command does not independently prove that the path originated from an authorized picker selection.

This must be replaced with an authorization-preserving import design and covered by negative tests before release. Review all other native commands and future plugins for equivalent trust-boundary issues.

The current Tauri configuration and capability file are not proof that arbitrary native code is sandboxed. Review and test the complete native application, not only the frontend permissions.

## 11. Change control

This standard is additive and release-governing. It does not authorize changes to historical repositories, unrelated projects, or original research materials. Implementation changes belong only on the authorized MFX-DJ development branch and must preserve existing source history.

Any exception requires a documented security review, explicit risk acceptance, compensating controls, and a time-limited remediation plan. No exception may silently waive the release-blocking rule in Section 1.
