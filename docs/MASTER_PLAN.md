<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Master Plan

## Phase 1 — Contract and documentation

**Status: documentation baseline.**

Deliverables:
- Define project purpose, scope, architecture, and V1/V2 boundaries.
- Document all six transformation steps.
- Define CLI and input/output behavior.
- Specify randomness requirements and list unresolved RNG decisions.
- Define testing and quality gates.
- Add repository README, MIT license, copyright convention, and contribution guidance.

No source implementation, build, executable test run, dependency installation, or system modification is part of this phase.

## Phase 2 — Algorithm contract closure

Before implementation:
- Resolve Step Five hexadecimal-add output encoding.
- Confirm the prime-number mapping for Step Five.
- Decide the probability distribution for Step Five operation selection.
- Specify the custom PRNG, entropy source, seed lifecycle, and reproducibility policy.
- Define empty-input behavior.
- Define text output naming, destination selection, and collision policy.
- Define resource limits and behavior for very large inputs.

## Phase 3 — Rust foundation

- Establish Cargo project and module boundaries.
- Add CLI argument parsing and input validation.
- Implement byte-oriented input abstraction.
- Implement the RNG module only after its contract is approved.
- Implement BLAKE3 integration.

## Phase 4 — Pipeline implementation

Implement each step as an isolated, testable component. Preserve stage boundaries and verify intermediate outputs using test vectors.

## Phase 5 — V1 validation

- Unit tests for every transformation.
- Integration tests for text and file modes.
- Boundary, malformed-input, and large-input tests.
- Cross-check BLAKE3 output against known vectors.
- Confirm no input file is modified.
- Document the actual runtime behavior and limitations.

## Phase 6 — V1 release

- Finalize CLI help and user documentation.
- Publish source and release artifacts.
- Tag the release only after all acceptance gates pass.

## Phase 7 — V2 directory support

- Accept a directory as input.
- Traverse nested directories recursively.
- Define whether each file produces its own output or the directory becomes one aggregate artifact.
- Define handling for symlinks, permissions, hidden files, and unreadable entries.
- Preserve or explicitly map relative paths.
- Add tests for nested trees and partial failures.

## Change control

Any change to the transformation rules must update the algorithm specification, technical decisions, test vectors, and README summary together. Implementation must not silently resolve an open algorithm decision.
