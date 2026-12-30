<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Contributing

Thank you for your interest in Cypher Fuck Me (CFM).

## Current project status

CFM is in its documentation and specification phase. The Rust implementation has not started.

## Before proposing changes

1. Read the [README](README.md).
2. Read the [algorithm specification](docs/ALGORITHM_SPECIFICATION.md).
3. Check [technical decisions](docs/TECHNICAL_DECISIONS.md) for open or provisional items.
4. Keep documentation and test expectations aligned with the agreed algorithm.

## Rules for algorithm changes

- Do not silently alter any transformation step.
- Explain the reason and expected output impact.
- Update the algorithm specification and decision register.
- Add or update test vectors when implementation begins.
- Clearly identify behavior that is still undecided.

## Code contributions (future)

When code is introduced:
- Use Rust and keep modules focused.
- Preserve the stage boundaries described in the architecture.
- Add tests for new behavior and edge cases.
- Do not add dependencies without documenting why they are needed.
- Do not claim the tool is encryption or that its custom random generator is cryptographically secure without an appropriate review.
- Include the project copyright notice in new source and coding files, using the repository's agreed copyright holder string.

## License

By contributing, you agree that your contributions are made available under the repository's MIT License, subject to applicable law and repository contribution rules.

## Copyright

Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
