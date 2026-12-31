<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Roadmap

| Milestone | Scope | Status |
|---|---|---|
| Phase 1 | Project contract, initial documentation, MIT license, copyright and contribution guidance | Completed |
| Phase 2 | Close V1 decisions, define V2 directory contract, align documentation | Completed |
| Phase 3 | Rust foundation, V1 CLI/input, randomness, transformation pipeline, output safety, and cross-platform CI | Completed |
| Phase 4 | V1 deterministic pipeline validation and hardening | Completed |
| Phase 5 | V1 end-to-end tests and platform acceptance | Completed |
| Phase 6 | V1 release | Release automation prepared; public publication waits for matching tag v0.1.0 |
| Phase 7 | V2 recursive directory support | Frozen until V1 is complete, validated, and released |

## Phase 3 completed work

- Cargo manifest, committed Cargo.lock, and Rust module scaffold.
- Parsing of the approved V1 text and file command forms.
- Initial V2 folder command parsing and recursive raw-byte collection.
- UTF-8 preparation for direct text input and raw-byte acquisition for individual files.
- Production random sampling through rand 0.9 and injectable scripted random values for tests.
- Six-stage transformation pipeline and BLAKE3-256 digest generation.
- Output path normalization, extension forcing, parent-directory creation, atomic create-new writing, and collision menu handling.
- Custom Name and Fast Rename behavior, including collision fallback.
- Post-preflight collision-race handling without recomputing the digest.
- Unix 0644 output permissions and Windows ACL enforcement through the Windows inbox icacls utility.
- Fixed-width progress renderer and six-stage progress callbacks.
- Two-attempt full-operation retry flow; retries re-read/revalidate input, re-check output, use a fresh random source, and restart progress.
- Responsive Ctrl+C cancellation, including while waiting for interactive terminal input.
- Semantic terminal colors with plain-text fallback.
- Unit tests for CLI parsing, input, transformation stages, deterministic RNG behavior, cancellation, directory collection, and output behavior.
- V1 CLI integration tests for text mode, raw-file mode, empty text rejection, and collision Skip behavior.
- Cross-platform GitHub Actions checks: formatting, compilation, all tests, and Clippy passed on Ubuntu and Windows.

## Phase 3 acceptance

**Completed.** No Phase 3 acceptance items remain.

## Phase 4 — V1 completed

- All six transformation stages have deterministic vectors and boundary coverage.
- Step One alternating-cycle and zero-pair suffix fast-forwards are exhaustively compared with naive repeated passes for short streams.
- Step Five mappings and hexadecimal boundaries, including maximum sums, are tested.
- BLAKE3-256 known vectors and exact UTF-8 hash input are verified.
- Large-input complexity and cooperative cancellation are covered.

## Phase 5 — V1 completed acceptance

- Ubuntu: 53 unit tests and 23 integration tests passed.
- Windows: 53 unit tests and 22 integration tests passed; the Unix-only SIGINT integration test is not run on Windows.
- Text and binary file modes, source preservation, empty inputs, Unicode/space paths, relative paths, default output names, nested directories, all collision branches, collision races, retry limits, progress restart/completion, Ctrl+C, help/version, and large inputs are covered.
- Unix 0644 permissions and Windows creator/Everyone ACL policy are tested.
- Formatting, compilation, all tests, Clippy with warnings denied, and optimized release builds passed on both platforms.
- Linux and Windows release archive packaging and SHA-256 checksum smoke tests passed.
- README, CLI, I/O, testing, and technical-decision documentation match the accepted V1 behavior.

## Release gates

V1 implementation and platform acceptance are complete. Public release publication remains a separate tag-triggered action. The completed gates are:
- All output-affecting decisions are reflected in implementation and tests.
- Each stage has deterministic test vectors.
- RNG bounded sampling is tested.
- BLAKE3 output is checked against known vectors.
- Text and file CLI flows pass integration tests.
- Input files remain unchanged.
- Output naming, collision, retry, cancellation, and progress policies are tested.
- User-facing documentation matches implemented behavior.

## V2 freeze

V2 is intentionally frozen. Do not extend the folder command, traversal, permissions, or V2 tests while V1 remains incomplete. Resume V2 only after the V1 public release has been published.
