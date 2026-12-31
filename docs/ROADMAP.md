<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Roadmap

| Milestone | Scope | Status |
|---|---|---|
| Phase 1 | Project contract, initial documentation, MIT license, copyright and contribution guidance | Completed |
| Phase 2 | Close V1 decisions, define V2 directory contract, align documentation | Documentation baseline recorded |
| Phase 3 | Rust foundation, V1 CLI/input, randomness, transformation pipeline, output safety, and cross-platform CI | Completed |
| Phase 4 | Deterministic pipeline validation and hardening | Not started |
| Phase 5 | End-to-end V1 tests and platform acceptance | In progress: baseline CLI integration tests and CI checks exist; broader acceptance coverage remains |
| Phase 6 | V1 release | Not started |
| Phase 7 | V2 recursive directory support | Initial collector implemented; full V2 contract remains incomplete |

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

## Phase 4 focus

Validate Steps One through Six against the normative specification with deterministic vectors, boundary cases, and property checks. Correct any implementation/specification mismatches before release.

## Phase 5 remaining acceptance criteria

- Expand deterministic vectors and boundary/property tests for every stage.
- Add broader integration coverage for retry, cancellation, output naming, collision branches, and large inputs.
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

## V2 gate

The initial V2 folder command and recursive collector are not a completed V2 release. Full V2 must still pass tests for recursive traversal, filesystem order, hidden files, empty inputs, symbolic-link boundaries and loops, duplicate link targets, output-directory exclusion, byte aggregation, permission elevation, original-user output ownership, global progress, and full-operation retry.
