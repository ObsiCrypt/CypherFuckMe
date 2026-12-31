<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Roadmap

| Milestone | Scope | Status |
|---|---|---|
| Phase 1 | Project contract, initial documentation, MIT license, copyright and contribution guidance | Completed |
| Phase 2 | Close V1 decisions, define V2 directory contract, align documentation | Documentation baseline recorded |
| Phase 3 | Rust foundation, V1 CLI/input, randomness, and transformation pipeline | In progress: progress renderer and stage callbacks connected; lifecycle ordering, retry, cancellation, Windows ACLs, and runtime verification pending |
| Phase 4 | Deterministic pipeline validation and hardening | Not started |
| Phase 5 | End-to-end V1 tests and platform acceptance | Not started |
| Phase 6 | V1 release | Not started |
| Phase 7 | V2 recursive directory support | Specification recorded; implementation not started |

## Phase 3 completed work

- Cargo manifest and module scaffold.
- Parsing of the approved V1 text and file command forms.
- UTF-8 preparation for direct text input and raw-byte acquisition for individual files.
- Production random sampling through `rand` and injectable scripted random values for tests.
- Six-stage transformation pipeline and BLAKE3-256 digest generation.
- Output path normalization, extension forcing, parent-directory creation, atomic create-new writing, and collision menu handling.
- Fixed-width progress renderer and six-stage progress callbacks, connected to the V1 flow.
- Initial unit tests for CLI parsing, input handling, and transformation-stage behavior.

## Phase 3 remaining acceptance criteria

- Resolve output collisions before starting progress; skipped operations must not display a progress bar.
- Finish progress at 100% only after output writing succeeds.
- Implement full-operation retry with fresh random values and progress reset.
- Implement immediate Ctrl+C cancellation and exit code behavior.
- Finish platform-specific output permissions, including Windows ACL enforcement.
- Cargo formatting, compilation, and relevant tests pass in a suitable Rust environment.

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

V2 implementation must pass tests for recursive traversal, filesystem order, hidden files, empty inputs, symbolic-link boundaries and loops, duplicate link targets, output-directory exclusion, byte aggregation, permission elevation, output ownership, and full-operation retry.
