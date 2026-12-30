<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Roadmap

| Milestone | Scope | Status |
|---|---|---|
| Phase 1 | Documentation, scope, algorithm contract baseline, MIT license | In progress |
| Phase 2 | Close algorithm and RNG ambiguities | Not started |
| Phase 3 | Rust project foundation and CLI | Not started |
| Phase 4 | Implement the six pipeline stages | Not started |
| Phase 5 | Unit, integration, boundary, and acceptance tests | Not started |
| Phase 6 | V1 release | Not started |
| Phase 7 | Directory and recursive processing (V2) | Deferred |

## Release gates

V1 must not be considered complete until:
- All open decisions that affect output are resolved.
- Each stage has approved test vectors.
- RNG behavior and bounded sampling are tested.
- BLAKE3 output is checked against known vectors.
- Text and file CLI flows pass integration tests.
- Input files remain unchanged.
- Output collision and error policies are tested.
- User-facing documentation matches implemented behavior.

## V2 gate

Directory processing begins only after V1 behavior is stable. V2 requires a separate specification for traversal, output layout, symlinks, permissions, and partial failures.
