<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Cypher Fuck Me (CFM)

**A Rust-first, intentionally lossy data-transformation project.**

> Status: Phase 1 — specification and documentation. Implementation has not started.

Cypher Fuck Me (CFM) is a command-line project that accepts text or a single file, transforms its byte representation through a sequence of bit, decimal, and randomized operations, then produces a BLAKE3 digest saved with the `.cypherfuckme` extension.

CFM is deliberately **non-reversible**. It is not encryption, not a compression format, and not a replacement for a cryptographic password-hashing or authenticated-encryption scheme.

## Project goals

- Provide a small, terminal-first tool.
- Begin with text and individual files of arbitrary type.
- Implement the initial application in Rust.
- Keep each transformation stage isolated and testable.
- Produce a deterministic BLAKE3 digest for a given final Step Five string.
- Keep the pipeline intentionally lossy; recovery of original input is not a requirement.
- Add directory and recursive processing in V2, not V1.

## Current scope

| Capability | V1 | V2 |
|---|---:|---:|
| Direct text input | Yes | Yes |
| One arbitrary file as raw bytes | Yes | Yes |
| `.cypherfuckme` output | Yes | Yes |
| Directory input | No | Yes |
| Recursive nested directories | No | Yes |

## Pipeline overview

1. **Binary representation:** text is encoded as UTF-8 bytes; files are read as raw bytes. Each byte is logically represented by eight bits, concatenated without separators.
2. **Step One — run transformation:** process maximal runs of identical bits and replace each run according to its length. Repeat a randomly selected number of iterations.
3. **Step Two — binary to decimal:** split the resulting bit sequence into groups of up to eight bits, convert each group to decimal, and concatenate the decimal representations.
4. **Step Three — decimal grouping:** split the decimal digit string into groups of three; divide each complete group by four using integer division; leave a shorter final group unchanged.
5. **Step Four — digit substitution:** replace every digit with a newly generated digit from 1 through 9 that differs from the original.
6. **Step Five — randomized symbol transformation:** independently choose one of six operations for each digit.
7. **Step Six — digest:** hash the complete Step Five string with BLAKE3 and represent the 256-bit digest as 64 hexadecimal characters.

The exact normative rules and unresolved details are documented in [the algorithm specification](docs/ALGORITHM_SPECIFICATION.md).

## CLI concept

```powershell
cypherfuckme text "hello hh19>/+"
cypherfuckme file "C:\path\image.png"
```

These commands describe the planned interface; no executable is provided in Phase 1.

## Output

For a file input, the planned output name is:

```text
[original filename].cypherfuckme
```

The output content is the final BLAKE3 hexadecimal digest. The output naming rule for direct text input and output collision behavior remain open decisions.

## Technology direction

- Language: Rust.
- Initial interface: CLI / terminal.
- BLAKE3: established digest implementation via the Rust `blake3` crate.
- Files: Rust standard library filesystem APIs.
- Randomness: custom PRNG logic is required by the current design constraint; secure entropy acquisition and PRNG construction must be specified before implementation. See [Random Engine](docs/RANDOM_ENGINE.md).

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

## Important security note

CFM is an experimental lossy transformation pipeline. Its random stages and BLAKE3 output do not make it a secure encryption system. Do not use it to protect confidential information or as a substitute for standard cryptographic protocols.

## License

This project is licensed under the [MIT License](LICENSE).

## Copyright

Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
