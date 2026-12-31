<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Master Plan

## Phase 1 — Project contract and documentation

**Status: completed.**

- Project purpose, scope, architecture, and V1/V2 boundaries documented.
- Six-stage transformation pipeline specified.
- CLI, input/output, testing, license, copyright, and contribution conventions established.

## Phase 2 — Decision closure and specification alignment

**Status: completed.**

The user's decisions for V1 and V2-specific behavior are captured in the decision register and normative specifications.

## Phase 3 — Rust foundation

**Status: completed.**

Completed:
- Created the Cargo package, committed Cargo.lock, and established the Rust module layout.
- Added cross-platform GitHub Actions validation for Ubuntu and Windows.
- Implemented the V1 text/file CLI parser, V1 help/version flags, and the experimental V2 folder parser retained but frozen.
- Implemented V1 output-directory detection: existing directories and trailing-separator destinations use the mode-specific default filename.
- Implemented UTF-8 text preparation, raw-byte file reading, and empty-input rejection.
- Implemented production rand 0.9 inclusive uniform sampling and deterministic scripted RNG support for tests.
- Implemented all six transformation stages and BLAKE3-256 digest generation.
- Added cancellation checks inside long-running stages and between stages, including cancellable chunked file reads, bit conversion, run reduction, Steps Two/Three, digit operations, and BLAKE3 hashing.
- Added exact Step One fast-forwards for alternating two-state cycles and the pathological alternating-prefix/zero-pair suffix trajectory, verified against naive repeated passes for all short bit streams.
- Implemented output extension normalization, nested parent-directory creation, create-new collision-safe writes, and partial-output cleanup.
- Implemented Unix 0644 output permissions and Windows read/write/delete owner plus read-only Everyone ACL handling.
- Implemented the collision menu, Custom Name/Fast Rename behavior, and post-preflight collision-race re-entry without rerunning the transformation.
- Implemented a fixed-width progress renderer with two-decimal percentages and Unicode/ASCII fallback.
- Implemented the maximum-two-attempt full-operation retry policy with input revalidation, output revalidation, fresh random values, and progress restart.
- Made Ctrl+C cancellation responsive while waiting for interactive terminal input on Windows and Unix; cancellation exits without retry.
- Added capability-aware semantic terminal colors with plain-text fallback.
- Added deterministic unit tests, BLAKE3 known-vector verification, directory traversal unit tests, V1 CLI integration tests, output permission checks, retry/cancellation tests, and large-input coverage.
- Verified formatting, compilation, all tests, and Clippy on both Ubuntu and Windows through GitHub Actions.

Phase 3 has no remaining acceptance items. The initial V2 directory collector exists, but the full V2 contract remains a separate later phase.

## Phase 4 — V1 pipeline validation and hardening

**Status: in progress. V1 only.**

- Expand deterministic test vectors for all six stages and edge cases.
- Verify Step One fixed iteration semantics, including short streams and cycle optimization equivalence.
- Verify every Step Five mapping and hexadecimal boundary.
- Verify BLAKE3 known vectors and exact UTF-8 hash input.
- Review complexity and cancellation responsiveness for large and adversarial inputs.
- Correct all implementation/specification mismatches before V1 release.

## Phase 5 — V1 validation

**Status: in progress. V1 only.**

- Unit tests for every transformation stage and deterministic boundary vectors.
- Integration tests for text and individual-file modes, including Unicode/space paths and output-directory defaults.
- Boundary, invalid-input, cancellation, and large-input tests.
- BLAKE3 known-vector verification.
- Confirm source files are never modified.
- Verify every collision branch, the preflight/write collision race, retry, progress, and permission behavior on Ubuntu and Windows.
- Require formatting, compilation, all tests, and Clippy to pass on both platforms after the final V1 change.

## Phase 6 — V1 release

**Status: release automation prepared; publication is blocked on Phase 4/5 acceptance and the matching Cargo-version tag.**

- Finalize CLI help and user documentation.
- Publish source and release artifacts.
- Tag a release only after all V1 acceptance gates pass.

## Phase 7 — V2 directory support

**Status: frozen. Do not implement or extend V2 until V1 is complete, validated, and released.**

Existing experimental folder code and documentation are retained but are outside the current work scope. No V2 acceptance work is active. When V1 is released, resume the separately specified V2 contract:
- One directory input per operation.
- Recursive traversal in filesystem order.
- Hidden-file inclusion, empty-file handling.
- Internal symbolic-link traversal with canonical boundary checks and loop detection.
- Raw-byte concatenation into one output stream.
- One final .cypherfuckme output file.
- Permission preflight, elevation, output access policy, and directory error handling.
- Full-operation retry and one global progress bar.

## Change control

V1 decisions are inherited by V2 whenever the behavior is shared. V2-specific rules may differ only where the V2 directory specification explicitly defines a directory-specific behavior. Any change to an accepted rule must update this plan, the decision register, the relevant specification, README, and tests together.
