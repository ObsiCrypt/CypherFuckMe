<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Technical Decisions

This file is the decision register. “Accepted” means part of the current project baseline; “Open” means implementation must wait for clarification.

| ID | Topic | Decision | Status |
|---|---|---|---|
| CFM-001 | Project name | Cypher Fuck Me (CFM) | Accepted |
| CFM-002 | Output extension | `.cypherfuckme` | Accepted |
| CFM-003 | Initial language | Rust | Accepted |
| CFM-004 | Initial interface | CLI / terminal | Accepted |
| CFM-005 | V1 input | Direct text and one arbitrary file | Accepted |
| CFM-006 | V2 input | Directory and recursive processing | Deferred |
| CFM-007 | File bytes | Process raw bytes, independent of file format | Accepted |
| CFM-008 | Text bytes | UTF-8 encoding | Accepted baseline |
| CFM-009 | Step One count | One random N in inclusive range [floor(B/2), B] | Accepted |
| CFM-010 | Step Two grouping | Up to 8 bits per group; no final padding | Accepted |
| CFM-011 | Step Three grouping | Groups of 3; full groups integer-divided by 4 | Accepted |
| CFM-012 | Step Four | Replace each digit with a different random digit 1–9 | Accepted |
| CFM-013 | Step Five | Six per-digit operation categories | Accepted baseline |
| CFM-014 | Step Six | BLAKE3-256, 64-character lowercase hex | Accepted |
| CFM-015 | Recoverability | Original input recovery is not required | Accepted |
| CFM-016 | License | MIT | Accepted |
| CFM-017 | Copyright holder string | ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki) | Accepted |
| CFM-018 | Step Five hex-add encoding | How sums are serialized | Open |
| CFM-019 | Step Five prime mapping | Prime sequence beginning at 7 by rank | Provisional; confirm |
| CFM-020 | Step Five distribution | Probability of each of six operations | Open |
| CFM-021 | RNG | Custom PRNG algorithm and entropy/seed policy | Open |
| CFM-022 | Empty input | Behavior when B=0 | Open |
| CFM-023 | Text output name | Default output filename | Open |
| CFM-024 | Output destination | Default path and optional override | Open |
| CFM-025 | Collision policy | Refuse, rename, or overwrite | Open |
| CFM-026 | Step Five hash input | UTF-8 bytes of exact Step Five string | Accepted baseline; revise only explicitly |

## Change policy

Any change to an accepted decision must be recorded here and reflected in the relevant specification and tests. Provisional and open decisions must not be silently treated as final.
