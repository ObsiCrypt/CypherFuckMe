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
| Phase 4 | V1 deterministic pipeline validation and hardening | In progress |
| Phase 5 | V1 end-to-end tests and platform acceptance | In progress |
| Phase 6 | V1 release | Cross-platform release workflow prepared; publication waits for V1 acceptance and a matching version tag |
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

## Phase 4 — V1 only

- Validate Steps One through Six against the normative specification with deterministic vectors, boundary cases, and property checks.
- Verify Step One cycle optimization preserves the exact result for all iteration counts.
- Test Step Five mappings and hexadecimal boundaries, including maximum sums.
- Verify exact BLAKE3-256 vectors and UTF-8 input bytes.
- Review large-input complexity and cancellation behavior.

## Phase 5 remaining acceptance criteria

- Expand deterministic vectors and boundary/property tests for every stage.
- Add broader integration coverage for retry, cancellation, output naming, every collision branch, and large inputs.
- Test existing-directory and trailing-separator output destinations with V1 default filenames.
- Verify paths containing spaces and non-ASCII characters on both platforms.
- Verify input files remain unchanged for all supported file types.
- Complete V1 platform acceptance, including output permission semantics and terminal behavior.
- Ensure README and specifications match the final validated behavior.

## Release gates

V1 must not be considered complete until:
- All output-affecting decisions are reflected in implementation and tests.
- Each stage has deterministic test vectors.
- RNG bounded sampling is tested.
- BLAKE3 output is checked against known vectors.
- Text and file CLI flows pass integration tests.
- Input files remain unchanged.
- Output naming, collision, retry, cancellation, and progress policies are tested.
- User-facing documentation matches implemented behavior.

## V2 freeze

V2 is intentionally frozen. Do not extend the folder command, traversal, permissions, or V2 tests while V1 remains incomplete. Resume V2 only after V1 has passed all Phase 4 and Phase 5 gates and the V1 release is complete.
