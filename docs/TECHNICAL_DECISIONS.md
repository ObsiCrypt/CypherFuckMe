<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Technical Decisions

This file is the decision register. Accepted decisions form the current baseline. Open items must be resolved before the relevant implementation or release.

| ID | Topic | Decision | Status |
|---|---|---|---|
| CFM-001 | Project name | Cypher Fuck Me (CFM) | Accepted |
| CFM-002 | Output extension | `.cypherfuckme` | Accepted |
| CFM-003 | Initial language | Rust | Accepted |
| CFM-004 | Initial interface | CLI / terminal | Accepted |
| CFM-005 | V1 input | Direct text and one arbitrary file | Accepted |
| CFM-006 | V2 input | Directory and recursive processing | Deferred |
| CFM-007 | File bytes | Process raw bytes, independent of file format | Accepted |
| CFM-008 | Text bytes | UTF-8 encoding | Accepted |
| CFM-009 | Step One count | Select one uniformly random `N` in inclusive range `floor(B/2)..=B`; reuse it for all iterations | Accepted |
| CFM-010 | Step Two grouping | Up to 8 bits per group; no final padding | Accepted |
| CFM-011 | Step Three grouping | Groups of 3; complete groups integer-divided by 4; short final group unchanged | Accepted |
| CFM-012 | Step Four | Replace each digit with a different uniformly selected digit 1–9 | Accepted |
| CFM-013 | Step Five operations | Six operations selected independently and uniformly using integer range 1–6 | Accepted |
| CFM-014 | Step Six | BLAKE3-256, 64-character lowercase hexadecimal output | Accepted |
| CFM-015 | Recoverability | Original input recovery is not required | Accepted |
| CFM-016 | License | MIT | Accepted |
| CFM-017 | Copyright holder | ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki) | Accepted |
| CFM-018 | Step Five hex-add encoding | Add random hex value 0–F to digit value; encode sum as exactly two uppercase hexadecimal characters | Accepted |
| CFM-019 | Step Five prime mapping | 1→7, 2→13, 3→17, 4→19, 5→23, 6→29, 7→31, 8→37, 9→41 | Accepted |
| CFM-020 | Step Five distribution | Uniform 1/6 probability for each operation, independently per digit | Accepted |
| CFM-021 | RNG library | Use Rust `rand` crate; do not use a crate named `random`; no custom PRNG for V1 | Accepted |
| CFM-022 | Empty input | Reject empty text and zero-byte files before processing | Accepted |
| CFM-023 | Text output name | User supplies output path with `--output` | Accepted |
| CFM-024 | Output destination | User supplies output path with `--output` for text and file modes | Accepted |
| CFM-025 | Collision policy | Prompt for Overwrite, Skip, or Rename; Rename adds the next available numeric suffix | Accepted |
| CFM-026 | Step Five hash input | UTF-8 bytes of the exact Step Five string | Accepted |
| CFM-027 | Step Four bounded sampling | Uniform random integer from 1 through 9, inclusive; redraw on equality | Accepted |
| CFM-028 | Step One bound sampling | Uniform random integer from `floor(B/2)` through `B`, inclusive, selected once | Accepted |

## Remaining implementation decisions

The eight Q&A decisions above are closed. The following implementation details remain open and must not be silently presented as user-approved algorithm changes:

- Exact `rand` crate version and API selection.
- Exact collision prompt wording and non-interactive behavior.
- Default directory semantics for relative output paths.
- Safe atomic output-write strategy and race handling.
- Maximum input size and resource limits.
- Whether output serialization includes a trailing newline.
- Exact CLI parser crate and help/error presentation.

## Change policy

Any change to an accepted algorithm decision must be recorded here and reflected in the relevant specification, README summary, and test vectors. Implementation must not silently resolve an open algorithm decision.
