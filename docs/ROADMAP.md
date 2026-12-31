<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Roadmap

| Milestone | Scope | Status |
|---|---|---|
| Phase 1 | Project contract, initial documentation, MIT license, copyright and contribution guidance | Completed |
| Phase 2 | Close V1 decisions, define V2 directory contract, align documentation | Documentation baseline recorded |
| Phase 3 | Rust project foundation and CLI/input/output infrastructure | Started: Cargo manifest and module scaffold committed; runtime behavior pending |
| Phase 4 | Implement the six transformation stages | Not started |
| Phase 5 | Unit, integration, boundary, platform, and acceptance tests | Not started |
| Phase 6 | V1 release | Not started |
| Phase 7 | V2 recursive directory support | Specification recorded; implementation not started |

## Phase 3 remaining acceptance criteria

- CLI parses the approved text and file commands.
- Empty input is rejected before progress begins.
- Text is encoded as UTF-8 and files are read as raw bytes.
- Approved random and BLAKE3 dependencies are integrated behind testable interfaces.
- Output path normalization, collision handling, safe writing, and permissions are implemented.
- V1 progress reporting is implemented.
- Cargo formatting, compilation, and relevant tests pass.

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
