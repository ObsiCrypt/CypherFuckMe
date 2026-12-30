<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Testing Strategy

No executable tests are run in Phase 1. This document defines the validation approach for implementation phases.

## Step One

- Zero-run lengths: even and odd.
- One-run lengths: prime and non-prime, including 1.
- Mixed alternating runs.
- Empty stream policy once decided.
- Verify that each pass processes maximal runs from its input and does not reprocess output during that pass.
- Verify N is selected once and reused for every iteration.
- Verify the inclusive bounds for N.

## Step Two

- Exact 8-bit groups.
- Multiple full groups.
- Final group of 1–7 bits.
- Leading zeroes in groups.
- Confirm no padding and no separators.

## Step Three

- Exact three-digit groups.
- Values divisible by four and values with remainders.
- One- and two-digit final groups.
- Leading zeroes in the digit string and group parsing/serialization behavior.

## Step Four

- Each input digit 0–9.
- Generator returns the original digit and must redraw.
- Verify output is always in 1–9 and never equals its corresponding input digit.

## Step Five

- All six operations for every possible input digit 1–9.
- Letter rank mapping.
- Hex addition boundaries 0 and F, including sums above 15.
- Prime mapping.
- Deletion and output-length changes.
- Operation-selection distribution once approved.

## Step Six

- Known BLAKE3-256 test vectors.
- Empty string digest, once empty Step Five behavior is defined.
- UTF-8 non-ASCII input.
- Exactly 32 digest bytes and 64 lowercase hexadecimal characters.

## CLI and integration

- Text mode with ASCII and Unicode.
- File mode with arbitrary binary data and arbitrary extension.
- Paths containing spaces and non-ASCII characters.
- Missing/unreadable files.
- Output path collision.
- Large inputs and resource limits.
- Confirm source file contents and metadata are not unintentionally modified.

## Testability requirements

Inject a deterministic test RNG or scripted random values so every branch can be tested without depending on real entropy. Keep test-only deterministic behavior separate from production defaults.
