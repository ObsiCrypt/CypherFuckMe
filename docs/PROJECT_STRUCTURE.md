<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Project Structure

This is the current repository structure after implementing the V1 CLI/input, transformation, and initial output layers. Some planned modules are not yet present and will be added in later implementation steps.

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

- main.rs: parses V1 commands, prepares input, runs the transformation, writes the digest, and handles output collisions.
- cli.rs: parses the approved V1 text/file command forms and validates required arguments.
- input/: UTF-8 text preparation and raw file-byte reading, including empty-input rejection.
- engine/: implements all six transformation stages and BLAKE3-256 digest generation.
- random/: production rand-backed uniform inclusive-range sampling and a scripted source for deterministic tests.
- progress/: V1-style global progress display; not yet implemented.
- output/: extension normalization, path resolution, parent creation, create-new digest writing, and collision-safe file creation.

## Planned later modules

- directory/: V2 recursive traversal, canonical symbolic-link checks, loop detection, and raw-byte aggregation.
- permissions/: privilege preflight and output ownership/ACL handling.
- engine/step1.rs through step6.rs: optional future extraction of the current stage functions into isolated modules.
- output/naming.rs and output/writer.rs: dedicated output concerns.
- tests/: algorithm, CLI, directory, permission, and end-to-end coverage.

## Dependencies

- blake3: BLAKE3-256 digest implementation; integrated in the transformation pipeline.
- rand: approved random-number generation; integrated through RandomSource.
- Rust standard library: filesystem, paths, process, I/O, and core types.
- No CLI parser dependency has been added; the current parser uses the standard library.
- Platform-specific APIs may be required for elevation and output ACL/ownership.

The Cargo manifest currently declares `rand` 0.9 and `blake3` 1.x. Exact resolved versions and the Cargo.lock file will be established by a Cargo build in the implementation environment.
