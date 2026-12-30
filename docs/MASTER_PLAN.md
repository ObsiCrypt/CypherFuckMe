<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Master Plan

## Phase 1 — Project contract and documentation

**Status: completed documentation baseline.**

Deliverables:
- Define project purpose, scope, architecture, and V1/V2 boundaries.
- Document the six transformation steps.
- Document CLI and input/output behavior.
- Establish the testing strategy.
- Add README, MIT license, copyright convention, and contribution guidance.

No source implementation, build, executable test run, dependency installation, or system modification was part of Phase 1.

## Phase 2 — Algorithm contract closure

**Status: Q&A decisions recorded; implementation has not started.**

Confirmed decisions:
- Step Five hexadecimal addition emits exactly two uppercase hexadecimal characters.
- Prime replacement mapping is 1→7, 2→13, 3→17, 4→19, 5→23, 6→29, 7→31, 8→37, 9→41.
- Step Five selects uniformly from six operations using a random integer from 1 through 6 for each digit.
- Use the Rust `rand` crate; do not use a crate named `random`; do not build a custom PRNG for V1.
- Step One selects one uniformly random iteration count from `floor(B/2)..=B` and reuses it.
- Reject empty text and zero-byte files.
- Require user-supplied `--output` path for text and file modes.
- On output collision, offer Overwrite, Skip, or Rename with an incrementing numeric suffix.

The accepted decisions are recorded in [Technical Decisions](TECHNICAL_DECISIONS.md), [Algorithm Specification](ALGORITHM_SPECIFICATION.md), [Random Engine](RANDOM_ENGINE.md), and the CLI/input-output specifications.

Remaining implementation details are listed in the decision register. They must be settled before the affected implementation behavior is finalized.

## Phase 3 — Rust foundation

After implementation is explicitly authorized:
- Establish the Cargo project and module boundaries.
- Add CLI argument parsing and input validation.
- Implement byte-oriented text/file input.
- Integrate the approved `rand` crate and deterministic test injection.
- Integrate BLAKE3.

## Phase 4 — Pipeline implementation

Implement each transformation stage as an isolated, testable component. Preserve stage boundaries and verify intermediate outputs using test vectors.

## Phase 5 — V1 validation

- Unit tests for every transformation.
- Integration tests for text and file modes.
- Boundary, malformed-input, and large-input tests.
- Cross-check BLAKE3 output against known vectors.
- Confirm no input file is modified.
- Validate output collision choices and safe file creation.
- Document actual runtime behavior and limitations.

## Phase 6 — V1 release

- Finalize CLI help and user documentation.
- Publish source and release artifacts.
- Tag a release only after all acceptance gates pass.

## Phase 7 — V2 directory support

- Accept a directory as input.
- Traverse nested directories recursively.
- Decide whether each file produces its own output or the directory becomes one aggregate artifact.
- Define handling for symlinks, permissions, hidden files, and unreadable entries.
- Preserve or explicitly map relative paths.
- Add tests for nested trees and partial failures.

## Change control

Any change to transformation rules must update the algorithm specification, technical decisions, test vectors, and README summary together. Implementation must not silently resolve an open algorithm decision.
