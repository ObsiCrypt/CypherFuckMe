<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Project Structure

This is the current repository structure after the initial Phase 3 foundation commit. Some planned modules are not yet present and will be added in later implementation steps.

~~~text
CypherFuckMe/
├── .gitignore
├── Cargo.toml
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
└── src/
    ├── main.rs
    ├── cli.rs
    ├── input/
    │   ├── mod.rs
    │   ├── text.rs
    │   └── file.rs
    ├── engine/
    │   └── mod.rs
    ├── random/
    │   └── mod.rs
    ├── progress/
    │   └── mod.rs
    └── output/
        └── mod.rs
~~~

## Current module responsibilities

- main.rs: process entry point; currently reports that runtime behavior is not implemented.
- cli.rs: reserved for argument parsing and interactive terminal behavior.
- input/: text UTF-8 preparation and raw file reading.
- engine/: six-stage transformation pipeline.
- random/: approved rand integration and bounded sampling abstraction.
- progress/: V1-style global progress display.
- output/: extension normalization, path resolution, collision handling, safe writing, and serialization.

## Planned later modules

- directory/: V2 recursive traversal, canonical symbolic-link checks, loop detection, and raw-byte aggregation.
- permissions/: privilege preflight and output ownership/ACL handling.
- engine/step1.rs through step6.rs: isolated transformation stages.
- output/naming.rs and output/writer.rs: dedicated output concerns.
- tests/: algorithm, CLI, directory, permission, and end-to-end coverage.

## Dependencies

- blake3: BLAKE3 digest implementation.
- rand: approved random-number generation.
- Rust standard library: filesystem, paths, process, I/O, and core types.
- A CLI parser crate may be selected later if needed; no parser dependency has been added.
- Platform-specific APIs may be required for elevation and output ACL/ownership.

The Cargo manifest currently declares `rand` 0.9 and `blake3` 1.x. Exact resolved versions and the Cargo.lock file will be established by a Cargo build in the implementation environment.
