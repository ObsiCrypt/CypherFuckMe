<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Roadmap

| Milestone | Scope | Status |
|---|---|---|
| Phase 1 | Project contract, initial documentation, MIT license, copyright and contribution guidance | Completed |
| Phase 2 | Close V1 decisions, define V2 directory contract, align documentation | Documentation baseline recorded |
| Phase 3 | Rust project foundation and CLI implementation | Not started; requires explicit implementation authorization |
| Phase 4 | Implement the six transformation stages | Not started |
| Phase 5 | Unit, integration, boundary, platform, and acceptance tests | Not started |
| Phase 6 | V1 release | Not started |
| Phase 7 | V2 recursive directory support | Specification recorded; implementation not started |

## Phase 2 completion criteria

- V1 algorithm and random engine documented.
- V1 CLI, output naming, collision, retry, cancellation, terminal, and progress behavior documented.
- V2 traversal, symbolic links, aggregation, permissions, output ownership, retry, and progress documented.
- README, architecture, test strategy, master plan, roadmap, and decision register aligned.
- No implementation or executable tests performed.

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
