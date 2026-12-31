<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Project Structure

Current V2 repository structure. V2 is the unified product and retains V1 text/file commands while adding recursive folder processing.

~~~text
CypherFuckMe/
├── .github/
│   └── workflows/
│       ├── rust-ci.yml
│       ├── release-v1.yml
│       └── release-v2.yml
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
│   ├── WINDOWS_UAC_ACCEPTANCE.md
│   ├── PROJECT_STRUCTURE.md
│   ├── ROADMAP.md
│   ├── TECHNICAL_DECISIONS.md
│   └── TESTING_STRATEGY.md
├── src/
│   ├── main.rs
│   ├── cli.rs
│   ├── terminal.rs
│   ├── privilege.rs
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
    ├── v1_cli.rs
    └── v2_cli.rs
~~~

## Current module responsibilities

- main.rs: unified command orchestration, complete-operation retry, collision handling, global progress integration, cooperative Ctrl+C cancellation, and folder privilege preflight.
- cli.rs: standard-library parser and help text for text, file, and folder commands plus help/version flags.
- terminal.rs: semantic terminal colors with terminal-capability, NO_COLOR, and plain-text fallback handling.
- privilege.rs: Linux sudo relaunch and original UID/GID handling; Windows UAC relaunch, original-user SID forwarding, and argument quoting.
- input/text.rs: UTF-8 text preparation and empty-input rejection.
- input/file.rs: readable/non-empty file preflight, first-byte retention, cancellable chunked raw-byte reading, and zero-byte rejection before progress.
- input/directory.rs: recursive raw-byte collection, filesystem-order traversal, hidden-file inclusion, empty-file skipping, canonical symbolic-link boundary checks, loop avoidance, and output exclusion.
- engine/: six transformation stages, cancellation checks, and BLAKE3-256 digest generation.
- random/: production rand-backed inclusive uniform sampling and a scripted deterministic test source.
- progress/: fixed-width global progress rendering and stage-completion updates.
- output/: extension normalization, path resolution, parent creation, create-new digest writing, collision safety, and Unix/Windows output permissions, including original-user folder output access.
- tests/v1_cli.rs: V1 text/file end-to-end regression coverage.
- tests/v2_cli.rs: V2 folder end-to-end acceptance coverage, including platform-specific privilege and output behavior.

## Release workflows

- rust-ci.yml validates formatting, compilation, unit/integration tests, Clippy, optimized builds, and platform package/checksum smoke tests on Ubuntu and Windows.
- release-v1.yml is retained for the historical v0.1.0 tag only.
- release-v2.yml validates v0.2.x tags, builds Linux and Windows x86_64 archives, creates SHA-256 files, verifies checksums, and publishes GitHub Releases.

## Dependencies

- blake3: BLAKE3-256 digest implementation.
- rand: production random-number generation; manifest requirement 0.9.
- ctrlc: Ctrl+C signal handling.
- Rust standard library: CLI argument parsing, filesystem, paths, process, I/O, channels, and terminal capability detection.
- No external CLI parser dependency is used.
- Windows output ACLs use the Windows inbox whoami and icacls utilities; Unix file permissions use standard-library permission APIs.
- Cargo.lock records the resolved dependency graph for reproducible builds.
