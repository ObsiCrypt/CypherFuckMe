<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Testing Strategy

No executable tests are run as part of this documentation update. This document defines validation requirements for implementation phases.

## Random engine

- Verify Step One selects exactly one `N` in inclusive range `floor(B/2)..=B` and reuses it.
- Verify Step Four samples only 1–9 and redraws when the value equals the source digit.
- Verify Step Five operation selection samples 1–6 uniformly and independently for each digit.
- Verify hexadecimal addition samples 0–15.
- Use an injected deterministic test RNG or scripted values; do not rely on nondeterministic production entropy in unit tests.

## Step One

- Zero-run lengths: even and odd.
- One-run lengths: prime and non-prime, including 1.
- Mixed alternating runs.
- Verify maximal runs are processed from the pass input and generated bits are not reprocessed during the same pass.
- Verify the fixed iteration count is honored even when the stream becomes short.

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
- Leading zeroes and group parsing/serialization behavior.

## Step Four

- Each input digit 0–9.
- Generator returns the original digit and must redraw.
- Verify output is always 1–9 and never equals its corresponding input digit.

## Step Five

- All six operations for every input digit 1–9.
- Lowercase and uppercase rank mappings.
- Hex-add boundaries 0 and F, including sums above 15.
- Verify two-character uppercase hexadecimal encoding (for example, 0B and 18).
- Verify prime mapping for ranks 1–9.
- Verify deletion and output-length changes.
- Verify uniform operation selection over 1–6 using deterministic test inputs.

## Step Six

- Known BLAKE3-256 test vectors.
- Verify 32 digest bytes and 64 lowercase hexadecimal characters.
- Verify the exact UTF-8 bytes of the Step Five string are hashed.

## CLI and integration

- Text mode with ASCII and Unicode.
- File mode with arbitrary binary data and arbitrary extension.
- Empty text and zero-byte file rejection.
- Paths containing spaces and non-ASCII characters.
- Missing/unreadable files.
- Required `--output` handling.
- Existing output: Overwrite, Skip, and Rename.
- Rename suffix increments without replacing any existing candidate.
- Large inputs and resource limits.
- Confirm source file contents are not modified.

## Testability requirements

Inject a deterministic test RNG or scripted random values so every branch can be tested without depending on real entropy. Keep deterministic test behavior separate from production defaults.
