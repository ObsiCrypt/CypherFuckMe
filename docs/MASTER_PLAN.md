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

**Status: documentation baseline recorded.**

The user's decisions for V1 and V2-specific behavior are captured in the decision register and normative specifications.

## Phase 3 — Rust foundation

**Status: started; initial Cargo and module scaffolding committed.**

Completed in the initial Phase 3 step:
- Created the Cargo package manifest.
- Declared `rand` and `blake3` dependencies.
- Created the initial Rust source/module structure for CLI, input, engine, randomness, progress, and output.
- Added build-artifact ignores.

Remaining Phase 3 work:
- Implement CLI argument parsing and input validation.
- Implement UTF-8 text preparation and raw-byte file acquisition.
- Integrate bounded random sampling and deterministic test injection.
- Integrate BLAKE3 hashing.
- Implement safe output creation, extension normalization, collision handling, and permissions.
- Implement terminal progress reporting.
- Build and run checks once a suitable Rust toolchain/runtime is available and execution is authorized.

The current source scaffold is not a functioning CFM application. Do not describe Phase 3 as complete.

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
- Hidden-file inclusion, empty-file handling.
- Internal symbolic-link traversal with canonical boundary checks and loop detection.
- Raw-byte concatenation into one output stream.
- One final .cypherfuckme output file.
- Permission preflight, elevation, output access policy, and directory error handling.
- Full-operation retry and one global progress bar.

## Change control

V1 decisions are inherited by V2 whenever the behavior is shared. V2-specific rules may differ only where the V2 directory specification explicitly defines a directory-specific behavior. Any change to an accepted rule must update this plan, the decision register, the relevant specification, README, and tests together.
