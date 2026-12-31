<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Roadmap

| Milestone | Scope | Status |
|---|---|---|
| Phase 1 | Project contract, initial documentation, MIT license, copyright and contribution guidance | Completed |
| Phase 2 | Close V1 decisions, define V2 directory contract, align documentation | Documentation baseline recorded |
| Phase 3 | Rust project foundation and CLI/input/output infrastructure | In progress: V1 CLI parsing and input preparation implemented; build not yet verified |
| Phase 4 | Implement the six transformation stages | Not started |
| Phase 5 | Unit, integration, boundary, platform, and acceptance tests | Not started |
| Phase 6 | V1 release | Not started |
| Phase 7 | V2 recursive directory support | Specification recorded; implementation not started |

## Phase 3 completed work

- Cargo manifest and module scaffold.
- Parsing of the approved V1 text and file command forms.
- UTF-8 preparation for direct text input.
- Raw-byte acquisition for individual files.
- Initial unit tests for command parsing and input behavior.

## Phase 3 remaining acceptance criteria

- Integrate approved random sampling and deterministic test injection.
- Implement all six transformation stages and BLAKE3 output.
- Implement output path normalization, collision handling, safe writing, and permissions.
- Implement V1 progress reporting, retry, and cancellation behavior.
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
