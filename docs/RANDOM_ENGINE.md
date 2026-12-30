<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Random Engine

## Approved library

CFM uses the Rust rand crate. It must not depend on a crate named random and must not implement a custom PRNG for V1. The exact rand crate version and API are selected and pinned during implementation.

## Randomness consumers

| Consumer | Inclusive range | Rule |
|---|---:|---|
| Step One | floor(B/2)..=B | Select one N once per complete pipeline run and reuse it for every Step One pass. |
| Step Four | 1..=9 | Redraw only when the generated digit equals the source digit. |
| Step Five operation | 1..=6 | Independently select one of six operations for each digit. |
| Step Five hex addition | 0..=15 | Interpret the selected value as hexadecimal 0 through F. |

All bounded choices must be uniformly distributed. Use the rand crate's supported bounded-range facilities rather than manual modulo reduction.

## Retry behavior

A retry is a new complete operation attempt:
- Revalidate the input and output configuration.
- Re-scan and re-read all applicable input data.
- Rebuild the input byte stream from the beginning.
- Generate a fresh Step One iteration count and fresh Step Four/Step Five random choices.
- Do not reuse partial intermediate results or random values from the failed attempt.

A maximum of two attempts is permitted. After the second failed attempt, stop automatically.

## Reproducibility and tests

- Production runs use the library's normal random source and seed handling.
- Tests inject deterministic values or a deterministic test RNG so every branch can be verified.
- A test seed or deterministic test source must not become the production default.
- No public seed/configuration CLI is approved by this decision baseline.

## Security note

Random values are transformation choices, not a security boundary. Do not describe CFM as encryption or claim that its randomness makes the output cryptographically secure.

## Implementation boundary

No RNG code, dependency installation, or executable testing is part of this documentation phase.
