<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Master Plan

## Phase 1 — Project contract and documentation

**Status: completed.**

- Project purpose, scope, architecture, and V1/V2 boundaries documented.
- Six-stage transformation pipeline specified.
- CLI, input/output, testing, license, copyright, and contribution conventions established.

## Phase 2 — Decision closure and specification alignment

**Status: documented decision baseline completed; implementation has not started.**

Phase 2 records the user's decisions for the complete V1 behavior and the V2 directory-specific behavior. The README and normative specifications are aligned with the decision register.

Deliverables:
- Final V1 algorithm and random-engine contract.
- V1 CLI, path, collision, retry, cancellation, terminal, and progress behavior.
- V2 recursive traversal and symbolic-link rules.
- V2 one-directory-to-one-output aggregation contract.
- V2 permission elevation and output ownership/access policy.
- Updated architecture, test strategy, roadmap, and project tree.

No source implementation, build, executable test run, dependency installation, or system modification is included in Phase 2.

## Phase 3 — Rust foundation

Only after implementation is explicitly authorized:
- Establish the Cargo project and module boundaries.
- Add CLI argument parsing and input validation.
- Implement byte-oriented input acquisition.
- Integrate the approved rand crate and deterministic test injection.
- Integrate BLAKE3.
- Implement safe output creation, permissions, and progress reporting.

## Phase 4 — Pipeline implementation

Implement Steps One through Six as isolated, testable components. Preserve the exact stage order and validate intermediate results with deterministic test vectors.

## Phase 5 — V1 validation

- Unit tests for every transformation stage.
- Integration tests for text and individual-file modes.
- Boundary, invalid-input, cancellation, and large-input tests.
- BLAKE3 known-vector verification.
- Confirm source files are never modified.
- Verify collision, retry, progress, and permission behavior.

## Phase 6 — V1 release

- Finalize CLI help and user documentation.
- Publish source and release artifacts.
- Tag a release only after acceptance gates pass.

## Phase 7 — V2 directory support

Implement the separately specified V2 contract:
- One directory input per operation.
- Recursive traversal in filesystem order.
- Hidden-file inclusion, empty-directory and empty-file handling.
- Internal symbolic-link traversal with canonical boundary checks and loop detection.
- Raw-byte concatenation into one aggregate stream.
- One final .cypherfuckme output file.
- Permission preflight, elevation, output access policy, and directory error handling.
- Full-operation retry and one global progress bar.

## Change control

V1 decisions are inherited by V2 whenever the behavior is shared. V2-specific rules may differ only where the V2 directory specification explicitly defines a directory-specific behavior. Any change to an accepted rule must update this plan, the decision register, the relevant specification, README, and tests together.
