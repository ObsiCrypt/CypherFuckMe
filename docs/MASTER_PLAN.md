<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Master Plan

## Product direction

V2 is the unified current product. It retains the complete V1 text and individual-file capabilities and adds directory/folder processing. Users install and use one V2 binary; they do not install V1 and then V2 separately.

The published V1 release remains an immutable historical release. V2 must preserve all V1 behavior for shared functionality.

## Phase 1 — Project contract and documentation

**Status: completed.**

- Project purpose, scope, architecture, and V1/V2 boundaries documented.
- Six-stage transformation pipeline specified.
- CLI, input/output, testing, license, copyright, and contribution conventions established.

## Phase 2 — Decision closure and specification alignment

**Status: completed.**

Accepted V1 and V2-specific decisions are captured in the decision register and normative specifications. V1 is authoritative for shared behavior.

## Phase 3 — Rust foundation

**Status: completed for V1.**

The Rust package, modular architecture, six-stage engine, random source, input/output layers, terminal progress, cancellation, retry, collision handling, and cross-platform CI were implemented and validated for V1. Initial V2 folder parsing and collection code exists but is not yet accepted as production-ready.

## Phase 4 — V1 pipeline validation and hardening

**Status: completed.**

- Deterministic vectors cover all six stages and boundary values.
- Step One optimizations are verified against naive repeated passes.
- BLAKE3-256 known vectors and exact UTF-8 hash input are verified.
- Large-input behavior and cooperative cancellation are tested.

## Phase 5 — V1 platform validation

**Status: completed.**

- Ubuntu: 53 unit tests and 23 integration tests passed.
- Windows: 53 unit tests and 22 integration tests passed.
- Formatting, compilation, tests, Clippy, optimized builds, release packaging, and SHA-256 checks passed on both platforms.

## Phase 6 — V1 public release

**Status: completed.**

- Public release: [v0.1.0](https://github.com/ObsiCrypt/CypherFuckMe/releases/tag/v0.1.0).
- Windows x86_64 and Linux x86_64 packages and SHA-256 files were published.
- The V1 tag and release remain historical and immutable.

## Phase 7 — V2 repository audit and contract alignment

**Status: audit completed; implementation work follows the staged plan below.**

Audit findings on `main`:

- The six-stage engine and V1 text/file behavior are already implemented.
- A V2 `folder` parser and recursive raw-byte collector already exist, but folder mode is not included in public help and has no end-to-end CLI acceptance suite.
- Folder collection currently happens before the progress bar starts, so it does not satisfy the approved global progress lifecycle.
- V2 permission preflight, explicit elevation, and restoration of output ownership to the original user are not implemented.
- Existing folder collector unit tests cover basic aggregation, hidden files, empty files, internal/external symbolic links, loops, output exclusion, and empty trees, but they do not prove the complete folder command.
- Existing V1 stage tests validate the algorithm, but there is no dedicated V2 staged terminal-output test sequence.
- README, help text, and release workflow still describe V1 as the current product. The README is intentionally scheduled for the final documentation phase, after V2 acceptance.

## Phase 8 — V2 folder input and byte-stream foundation

**Status: implemented; cross-platform CI passed on Ubuntu and Windows. Linux sudo elevation and ownership restoration were exercised end to end. Windows UAC argument quoting and original-user SID handling are covered by automated tests. The project owner accepted the remaining interactive UAC risk and authorized progression without a separate manual run; this is recorded as owner acceptance, not as a completed interactive test.**

1. The `folder` command is exposed in CLI help and preserves the existing text/file command contracts.
2. Flat and nested folder fixtures confirm raw-byte concatenation in filesystem enumeration order, with no inserted separators or metadata.
3. Empty effective input is rejected before the progress bar starts and creates no output.
4. Permission preflight checks input-tree readability and output-directory writability. If required, CFM explicitly requests Administrator elevation on Windows or Root via sudo on Linux. Refusal exits immediately without Retry.
5. Directory traversal and cancellable 64 KiB file reads run inside the single global V1-style progress lifecycle. The bar begins at 0% before permission preflight and reaches 100% only after output creation and permission application.
6. Retry revalidates the folder, reruns permission preflight, rescans and rereads all eligible inputs, uses a fresh random stream, and restarts progress at 0%.
7. Elevated Linux folder output restores ownership to the original invoking user; V1 output behavior remains unchanged.

The implementation and current test suite passed Rust CI on Ubuntu and Windows.

## Phase 9 — V2 algorithm stages, one at a time

**Status: all six stages and the complete folder-byte pipeline passed on Ubuntu and Windows.**

Use deterministic test inputs and scripted random values. Each stage must have its own test and visible terminal output during the development test run. Do not advance until the current stage's expected and actual values match.

1. **Step One — completed:** input `0100000101000010`, selected iteration count `8`, result `0101010`; CI passed on Ubuntu and Windows.
2. **Step Two — completed:** input bits `0101010`, decimal result `42`; CI passed on Ubuntu and Windows.
3. **Step Three — completed:** folder pipeline `42 → 42`; division fixture `123456 → 30114`; CI passed on Ubuntu and Windows.
4. **Step Four — completed:** input `012`, replacement `123`; CI passed on Ubuntu and Windows.
5. **Step Five — completed:** input `123`, lowercase rank mapping, result `abc`; CI passed on Ubuntu and Windows.
6. **Step Six — completed:** BLAKE3-256 of `abc` matched the known vector; CI passed on Ubuntu and Windows.

**Full pipeline — completed:** folder bytes `[41, 42]` passed through stages `[1, 2, 3, 4, 5, 6]` and produced digest `4c0d05aab37ae964ce922552a23afec473b72e18006b1c29ef1ef89c514a76bb`; CI passed on Ubuntu and Windows. Production output remains the final digest; intermediate stage traces are test/development diagnostics, not additional user-facing output.

## Phase 10 — Recursive directory-tree acceptance

**Status: completed.**

Validated on Ubuntu and Windows, with Unix-specific permission and symbolic-link cases exercised on Ubuntu: nested directories at multiple depths, hidden files, empty files, filesystem-order aggregation, canonical output-directory exclusion, internal/external/broken symbolic links, loop prevention, duplicate internal-link encounters without deduplication, inaccessible nested-directory skipping, whole-operation failure for an unreadable eligible file, and source-file preservation. The aggregate is transformed exactly once by the six-stage pipeline. The final tree and folder CLI test suite passed cross-platform Rust CI on commit `807ef9bef71af789c832dd4ff82f3a637a1a3eef`.

## Phase 11 — Final output-file acceptance

**Status: automated output acceptance passed on Ubuntu and Windows. The project owner accepted the remaining interactive Windows UAC risk and authorized Phase 12 progression; no claim is made that an interactive UAC session was executed.**

Validated through the V2 folder CLI suite: one 64-character lowercase digest in one `.cypherfuckme` file, default output name/location, explicit `--output`, extension normalization, nested output-directory creation, collision Skip without overwrite, progress completion, empty-input rejection without progress, and full-operation retry after adding a source file. Linux CI also exercised actual sudo relaunch, original UID/GID restoration, folder Ctrl+C cancellation, and cleanup after an output-permission failure. Windows CI validated the V2 ACL path, original-user SID discovery/forwarding and selection, and elevation argument quoting.

Latest successful CI commit `1c88fc2c2852406119e18dff754518f1df56946e`: Ubuntu 70 unit + 23 V1 CLI + 10 V2 CLI tests passed; Windows 70 unit + 22 V1 CLI + 8 V2 CLI tests passed. Formatting, Clippy, optimized release builds, and Windows package smoke tests passed on both platforms. Windows CLI acceptance also verifies that the private SID forwarded to the elevated child is applied to the output ACL.

Owner acceptance: the project owner explicitly accepted proceeding without the interactive Windows UAC acceptance/refusal run. The documented procedure remains available for later manual validation. Automated Windows CI still covers UAC argument quoting, original-user SID forwarding, and ACL application.

## Phase 12 — Unified V2 documentation and release

**Status: documentation and release automation prepared; cross-platform release validation and publication pending.**

- Rewrite the root README as the single current V2 guide, documenting all retained V1 capabilities plus folder/tree processing.
- Document one installation path per supported operating system and one V2 command set. Users must not be instructed to install V1 separately.
- Align CLI help, algorithm, architecture, input/output, technical decisions, testing strategy, project structure, roadmap, and contribution guidance with the accepted V2 implementation.
- Add V2 release automation for `v0.2.x`; retain the historical V1 workflow pinned to `v0.1.0` and preserve its release.
- Run all Ubuntu and Windows acceptance gates, publish V2 packages and SHA-256 checksums, and verify the release assets.

## Change control

- V1 is the compatibility reference for shared behavior.
- V1's published tag/release is not modified.
- Implement and validate each phase in order. A failed check blocks progression until corrected and rerun.
- Do not mark a phase complete without test/CI evidence.
- The root README is updated only in Phase 12, after V2 implementation and acceptance are complete.
