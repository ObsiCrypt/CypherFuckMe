<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Contributing

Thank you for your interest in Cypher Fuck Me (CFM).

## Current project status

CFM is implementing and validating **V1**. V1 accepts direct text or one arbitrary file and applies the six-stage lossy transformation pipeline. V2 directory processing is frozen until V1 is fully validated and released.

## Before proposing changes

1. Read the [README](README.md).
2. Read the [algorithm specification](docs/ALGORITHM_SPECIFICATION.md).
3. Read the [CLI specification](docs/CLI_SPECIFICATION.md) and [input/output specification](docs/INPUT_OUTPUT_SPECIFICATION.md).
4. Check [technical decisions](docs/TECHNICAL_DECISIONS.md) for accepted behavior.
5. Keep implementation, documentation, and deterministic test vectors aligned.

## Rules for algorithm changes

- Do not silently alter any transformation step or random range.
- Explain the reason and expected output impact.
- Update the algorithm specification, technical decisions, README, and tests together.
- Preserve the intentional lossiness: CFM is not encryption and does not support recovery of original input.
- Use the approved Rust `rand` crate for production randomness; do not introduce a custom PRNG for V1.
- Use deterministic injected random values for algorithm tests.

## V1 code contributions

- Use Rust 2024 edition and keep modules focused.
- Preserve the six algorithm stage boundaries.
- Preserve raw-byte file handling and never modify source files.
- Preserve collision safety: never overwrite existing output files.
- Keep retry behavior to a maximum of two complete attempts.
- Keep Ctrl+C cancellation responsive and do not offer retry for cancellation.
- Keep terminal prompts and messages English-only.
- Add tests for new behavior, error paths, platform-specific behavior, and edge cases.
- Do not add dependencies without documenting why they are required.
- Do not begin or extend V2 implementation until V1 release acceptance is complete.

## Required local validation

Run before submitting V1 changes:

~~~bash
cargo fmt --all -- --check
cargo check --all-targets --locked
cargo test --all-targets --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
~~~

Changes are validated by GitHub Actions on Ubuntu and Windows. All matrix jobs must pass.

## Copyright notice

Include the following copyright notice in new source and documentation files:

`Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)`

## License

By contributing, you agree that your contributions are made available under the repository's MIT License, subject to applicable law and repository contribution rules.

## Copyright

Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
