<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Cypher Fuck Me (CFM)

**A Rust-first, intentionally lossy data-transformation project.**

> Status: Phase 2 — algorithm decisions recorded; implementation has not started.

Cypher Fuck Me (CFM) is a command-line application concept that accepts text or one arbitrary file, transforms its byte representation through a sequence of bit, decimal, and randomized operations, then writes a BLAKE3 digest to a `.cypherfuckme` file.

CFM is deliberately **non-reversible**. It is not encryption, compression, or a replacement for cryptographic password hashing or authenticated encryption.

## Goals and scope

- Lightweight terminal-first application.
- V1: direct text and one individual file of any type.
- Rust implementation.
- Isolated, testable transformation stages.
- Intentionally lossy processing; original-data recovery is not a requirement.
- V2: directory and recursive nested-directory processing.

| Capability | V1 | V2 |
|---|---:|---:|
| Direct text input | Yes | Yes |
| One arbitrary file as raw bytes | Yes | Yes |
| `.cypherfuckme` output | Yes | Yes |
| Directory input | No | Yes |
| Recursive directories | No | Yes |

## Transformation pipeline

1. **Binary representation:** text is encoded as UTF-8; files are read as raw bytes. Each byte is logically eight bits, concatenated without separators.
2. **Step One — run transformation:** maximal runs of equal bits are reduced to one bit according to run length. One random iteration count is selected from the inclusive range `floor(B/2)..=B`, where `B` is the original bit count, and reused for all iterations.
3. **Step Two — binary to decimal:** split into groups of up to eight bits, convert each group to decimal, and concatenate without separators. Do not pad a short final group.
4. **Step Three — divide groups by four:** split the decimal string into groups of three digits; integer-divide complete groups by four and leave a short final group unchanged.
5. **Step Four — digit replacement:** replace each digit with a random digit from 1 through 9 that differs from the original.
6. **Step Five — per-digit random operation:** choose uniformly from six operations: keep, lowercase letter, uppercase letter, hexadecimal addition, delete, or prime replacement.
7. **Step Six — digest:** hash the exact UTF-8 bytes of the Step Five string with BLAKE3-256 and write its 64-character lowercase hexadecimal representation.

The normative details are in [Algorithm Specification](docs/ALGORITHM_SPECIFICATION.md).

## Step Five mappings

- Lowercase: `1→a` through `9→i`.
- Uppercase: `1→A` through `9→I`.
- Hex addition: add a random hexadecimal value from `0` to `F` to the digit's numeric value; encode the result as exactly two uppercase hexadecimal characters (for example, `7 + 4 = 11 decimal = 0B`).
- Prime replacement: `1→7`, `2→13`, `3→17`, `4→19`, `5→23`, `6→29`, `7→31`, `8→37`, `9→41`.

## CLI concept

Text input with an explicit output path:

```powershell
cypherfuckme text "hello hh19>/+" --output "result.cypherfuckme"
```

File input:

```powershell
cypherfuckme file "C:\\path\\image.png" --output "C:\\results\\image.cypherfuckme"
```

The `text` and `file` modes are explicit; V1 does not guess whether an argument is text or a path. These commands describe the planned interface; no executable is provided yet.

## Randomness

The project will use the Rust `rand` crate (not a crate named `random`) for random-number generation. Bounded choices are inclusive where specified and uniformly selected. See [Random Engine](docs/RANDOM_ENGINE.md).

## Input and output

- Empty text and zero-byte files are rejected.
- The output path is supplied by the user with `--output`.
- If the output already exists, the user chooses **Overwrite**, **Skip**, or **Rename**. Rename finds the next available numbered name, such as `result (1).cypherfuckme`, without replacing an existing file.
- File input is never modified.

## Documentation

- [Vision](docs/VISION.md)
- [Master Plan](docs/MASTER_PLAN.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Algorithm Specification](docs/ALGORITHM_SPECIFICATION.md)
- [Random Engine](docs/RANDOM_ENGINE.md)
- [CLI Specification](docs/CLI_SPECIFICATION.md)
- [Input / Output Specification](docs/INPUT_OUTPUT_SPECIFICATION.md)
- [Project Structure](docs/PROJECT_STRUCTURE.md)
- [Roadmap](docs/ROADMAP.md)
- [Technical Decisions](docs/TECHNICAL_DECISIONS.md)
- [Testing Strategy](docs/TESTING_STRATEGY.md)
- [Contributing](CONTRIBUTING.md)

## Security note

CFM is an experimental lossy transformation pipeline. Randomized stages and a BLAKE3 digest do not make it an encryption system. Do not rely on CFM to protect confidential information.

## License

This project is licensed under the [MIT License](LICENSE).

## Copyright

Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
