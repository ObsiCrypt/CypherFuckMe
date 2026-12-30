<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Project Structure

The following is the planned V1 layout. It is a design tree, not an assertion that source files already exist.

```text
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
│   │   └── file.rs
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
│   └── output/
│       └── mod.rs
└── tests/
    ├── algorithm/
    ├── cli/
    └── integration/
```

## Module responsibilities

- `main.rs`: process entry point and top-level error handling.
- `cli.rs`: parse commands and dispatch modes.
- `input/`: text encoding and raw file reading.
- `engine/`: one module per transformation step.
- `random/`: PRNG, seed acquisition abstraction, and bounded sampling.
- `output/`: output naming, safe file creation, and digest serialization.
- `tests/`: unit, integration, and end-to-end test coverage.

## Planned dependencies

- `blake3`: BLAKE3 digest implementation.
- Rust standard library: filesystem, paths, I/O, and core types.
- A CLI parser crate may be selected during implementation.
- `getrandom`: candidate entropy interface for seed acquisition, subject to the RNG decision.
- `walkdir`: V2 candidate only.
- `rayon`: optional future parallelism; not required for V1.

Dependency selection must be recorded in the technical decisions document before adding dependencies.
