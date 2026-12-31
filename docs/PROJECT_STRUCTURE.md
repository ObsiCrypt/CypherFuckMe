<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Project Structure

This is the current repository structure after the Phase 3 Rust foundation and the initial V2 directory-collection work.

~~~text
CypherFuckMe/
├── .github/
│   └── workflows/
│       ├── rust-ci.yml
│       └── release-v1.yml
├── .gitignore
├── Cargo.toml
├── Cargo.lock
├── README.md
├── LICENSE
├── CONTRIBUTING.md
├── docs/
│   ├── VISION.md
│   ├── MASTER_PLAN.md
│   ├── ARCHITECTURE.md
│   ├── ALGORITHM_SPECIFICATION.md
│   ├── RANDOM_ENGINE.md
│   ├── CLI_SPECIFICATION.md
│   ├── INPUT_OUTPUT_SPECIFICATION.md
│   ├── V2_DIRECTORY_SPECIFICATION.md
│   ├── PROJECT_STRUCTURE.md
│   ├── ROADMAP.md
│   ├── TECHNICAL_DECISIONS.md
│   └── TESTING_STRATEGY.md
├── src/
│   ├── main.rs
│   ├── cli.rs
│   ├── terminal.rs
│   ├── input/
│   │   ├── mod.rs
│   │   ├── text.rs
│   │   ├── file.rs
│   │   └── directory.rs
│   ├── engine/
│   │   └── mod.rs
│   ├── random/
│   │   └── mod.rs
│   ├── progress/
│   │   └── mod.rs
│   └── output/
│       └── mod.rs
└── tests/
    └── v1_cli.rs
~~~

## Current module responsibilities

- main.rs: command orchestration, two-attempt retry policy, collision handling, progress integration, and cooperative Ctrl+C cancellation.
- cli.rs: standard-library parser for the approved V1 text/file forms and the initial V2 folder form.
- terminal.rs: semantic terminal colors with terminal-capability, NO_COLOR, and plain-text fallback handling.
- input/text.rs: UTF-8 text preparation and empty-input rejection.
- input/file.rs: readable/non-empty file preflight, first-byte retention, cancellable chunked raw-byte reading, and zero-byte rejection before progress.
- input/directory.rs: initial V2 recursive raw-byte collection, hidden-file inclusion, canonical symbolic-link boundary checks, loop avoidance, and output exclusion.
- engine/: six transformation stages, cancellation checks, and BLAKE3-256 digest generation.
- random/: production rand-backed inclusive uniform sampling and a scripted deterministic test source.
- progress/: fixed-width progress rendering and stage-completion updates.
- output/: extension normalization, path resolution, parent creation, create-new digest writing, collision safety, and Unix/Windows output permissions.
- tests/v1_cli.rs: V1 end-to-end coverage for text/file modes, default output naming, paths, collisions, retry, cancellation, help/version, and large inputs.

## Deferred implementation

- V2 privilege preflight/elevation and original-invoker ownership restoration.
- Full V2 progress accounting during directory enumeration and aggregation.
- V2 end-to-end acceptance tests for every traversal, permission, and retry edge case.
- Optional extraction of individual algorithm stages into separate modules.

## Dependencies

- blake3: BLAKE3-256 digest implementation.
- rand: production random-number generation; manifest requirement 0.9.
- ctrlc: Ctrl+C signal handling.
- Rust standard library: CLI argument parsing, filesystem, paths, process, I/O, channels, and terminal capability detection.
- No external CLI parser dependency is used.
- Windows output ACLs use the Windows inbox whoami and icacls utilities; Unix file permissions use standard-library permission APIs.
- Cargo.lock records the resolved dependency graph for reproducible builds.
- .github/workflows/rust-ci.yml validates both supported CI platforms, builds optimized binaries, packages platform archives, and verifies SHA-256 checksums.
- .github/workflows/release-v1.yml validates matching version tags, builds Linux/Windows x86_64 packages, generates SHA-256 checksums, and publishes GitHub Releases.
