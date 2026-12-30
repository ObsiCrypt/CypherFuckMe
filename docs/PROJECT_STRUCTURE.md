<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Project Structure

The following is a planned layout, not a statement that source files already exist.

~~~text
CypherFuckMe/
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
│   ├── input/
│   │   ├── mod.rs
│   │   ├── text.rs
│   │   ├── file.rs
│   │   └── directory.rs
│   ├── directory/
│   │   ├── mod.rs
│   │   ├── traversal.rs
│   │   ├── symlinks.rs
│   │   └── aggregation.rs
│   ├── permissions/
│   │   ├── mod.rs
│   │   ├── elevation.rs
│   │   └── output_acl.rs
│   ├── engine/
│   │   ├── mod.rs
│   │   ├── step1.rs
│   │   ├── step2.rs
│   │   ├── step3.rs
│   │   ├── step4.rs
│   │   ├── step5.rs
│   │   └── step6.rs
│   ├── random/
│   │   └── mod.rs
│   ├── progress/
│   │   └── mod.rs
│   └── output/
│       ├── mod.rs
│       ├── naming.rs
│       └── writer.rs
└── tests/
    ├── algorithm/
    ├── cli/
    ├── directory/
    ├── permissions/
    └── integration/
~~~

## Module responsibilities

- main.rs: process entry point and top-level error handling.
- cli.rs: parse commands, dispatch modes, and manage prompts.
- input/: text encoding and raw file reading.
- directory/: recursive traversal, canonical symbolic-link checks, loop detection, and raw-byte aggregation.
- permissions/: privilege preflight and output ownership/ACL handling.
- engine/: one module per transformation stage.
- random/: approved rand integration and bounded sampling abstraction.
- progress/: V1-style global progress display.
- output/: extension normalization, path resolution, collision handling, safe writing, and serialization.
- tests/: algorithm, CLI, directory, permission, and end-to-end coverage.

## Dependency direction

- blake3: BLAKE3 digest implementation.
- rand: approved random-number generation.
- Rust standard library: filesystem, paths, process, I/O, and core types.
- A CLI parser crate may be selected during implementation.
- A directory traversal helper crate may be evaluated during implementation; it must not bypass the specified canonical-path, loop, and boundary rules.
- Platform-specific APIs may be required for elevation and output ACL/ownership.

Dependency versions and exact crates beyond rand and blake3 must be selected and recorded before implementation. This document does not authorize dependency installation or source creation.
