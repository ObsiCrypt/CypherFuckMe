<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Random Engine

## Approved library direction

CFM will use the Rust **`rand` crate** for random-number generation. The project must not depend on a crate named `random`. The exact crate version and API will be selected and pinned during the implementation phase.

This decision replaces the earlier proposal to write a custom PRNG. CFM will not implement its own PRNG for V1.

## Randomness consumers

All random choices use the approved `rand`-based random source:

| Consumer | Required range | Usage |
|---|---|---|
| Step One | `floor(B/2)..=B` | Select one iteration count `N` once; reuse it for all Step One iterations. |
| Step Four | `1..=9` | Select a replacement digit; redraw if it equals the digit being replaced. |
| Step Five operation | `1..=6` | Independently select one of the six operations for every digit. |
| Step Five hex addition | `0..=15` | Select the added value, interpreted as hexadecimal 0 through F. |

## Selection rules

- Bounds shown above are inclusive.
- Step Five operation selection is uniform: each of the six operations has probability 1/6 for each digit.
- Step Four redraws only when the generated digit equals the current digit.
- Step One generates exactly one `N` per input and does not generate a new count for each iteration.
- Step Five hexadecimal values are uniformly selected from 0 through 15.

Use the `rand` crate's supported bounded-range facilities rather than implementing modulo-based range reduction manually.

## Reproducibility and testing

- Production runs use the library's normal random source and seed handling.
- Tests must be able to inject deterministic values or a deterministic test RNG so every branch can be verified.
- A test seed or deterministic test source must not silently become the production default.
- The exact public seed/configuration interface, if any, is not part of the V1 user-facing CLI unless separately approved.

## Security note

CFM's random values are transformation choices, not a security boundary. Do not describe the overall pipeline as encryption or claim that its randomness makes the output cryptographically secure. The selected `rand` APIs and their entropy behavior must be reviewed against the crate version chosen during implementation.

## Implementation boundary

No RNG code, dependency installation, or implementation is part of the documentation-only decision update. The dependency and API are to be pinned when the Rust implementation phase is authorized.
