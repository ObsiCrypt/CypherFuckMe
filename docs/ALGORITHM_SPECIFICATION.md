<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Algorithm Specification

This document defines the agreed V1 transformation pipeline.

## Input byte stream

- Text mode: encode the supplied text as UTF-8 bytes.
- File mode: read raw bytes without interpreting the file format.
- Interpret every byte as exactly eight bits.
- Concatenate bits in input order without spaces, separators, or line breaks.

Let the original bit stream be `X₀`, and let `B` be its original bit length.

## Step One — run transformation

Process the current bit stream from left to right. Identify maximal runs of identical bits. Replace each run with exactly one bit. Bits produced during a pass are not reprocessed until the next pass.

For a zero-run of length `n`:
- Even `n` → output `0`.
- Odd `n` → output `1`.

For a one-run of length `n`:
- Prime `n` → output `1`.
- Non-prime `n` → output `0`.
- Under the standard mathematical definition, 1 is not prime.

### Iteration count

Select one integer `N` uniformly at random from the inclusive range:

```text
floor(B / 2) <= N <= B
```

Select `N` once and reuse it for every Step One pass. The bounds are based on the original bit length `B`, not the shrinking intermediate length.

```text
X(i+1) = StepOne(X(i)), for i = 0 .. N-1
```

For V1, empty input is rejected before the pipeline, so `B` is greater than zero.

## Step Two — binary to decimal

- Split the Step One result into consecutive groups of up to eight bits.
- Convert each group from base 2 to its base-10 integer representation.
- Do not pad a final group shorter than eight bits.
- Concatenate decimal representations directly, without separators.

Example: `01000001 | 01000010 | 111` → `65 | 66 | 7` → `65667`.

## Step Three — three-digit groups divided by four

- Split the Step Two decimal digit string from left to right into groups of up to three characters.
- For every complete three-digit group, parse its integer value and perform integer division by four; discard the remainder.
- Leave a final one- or two-digit group unchanged.
- Concatenate results without separators.

Example: `65667123456` → `656 | 671 | 234 | 56` → `164 | 167 | 58 | 56` → `1641675856`.

## Step Four — random digit replacement

For each digit `d` in the Step Three result:
1. Generate an integer uniformly from 1 through 9, inclusive.
2. If it equals `d`, generate another value.
3. Replace `d` with the first generated value that differs from `d`.

Therefore, zero is always replaced, and digits 1–9 are replaced by a different digit in 1–9.

## Step Five — per-digit randomized operation

For every digit in the Step Four result, independently generate an integer uniformly from 1 through 6, inclusive. Apply exactly the operation assigned to that number:

| Random value | Operation | Rule |
|---:|---|---|
| 1 | Keep | Emit the digit unchanged. |
| 2 | Lowercase | Map ranks 1–9 to `a`–`i`. |
| 3 | Uppercase | Map ranks 1–9 to `A`–`I`. |
| 4 | Hex addition | Generate a hexadecimal value from 0 through F, add its numeric value to the digit, then encode the sum as exactly two uppercase hexadecimal characters. |
| 5 | Delete | Emit nothing for this digit. |
| 6 | Prime by rank | Map 1→7, 2→13, 3→17, 4→19, 5→23, 6→29, 7→31, 8→37, 9→41. |

Hex-add examples:
- `7 + 4 = 11` decimal → `0B`.
- `3 + A = 13` decimal → `0D`.
- The maximum sum is `9 + F = 24` decimal → `18` hexadecimal.

The six operations have equal selection probability (1/6 each), assuming the selected `rand` bounded-range API's uniform distribution. Each digit receives its own independent operation selection.

The Step Five result is a string. Its length can change because deletion emits no character and some replacements emit multiple characters.

## Step Six — BLAKE3

- Encode the complete Step Five string as UTF-8.
- Hash those exact bytes with BLAKE3-256.
- Encode the 32-byte digest as 64 lowercase hexadecimal characters.
- The 64-character digest is the final output content.

## Lossiness and determinism

The transformation is intentionally lossy and does not support recovery of the original input. BLAKE3 is deterministic for identical Step Five bytes, but randomized earlier stages mean separate executions of the same source input can produce different final digests.

## Input validation

Empty text and zero-byte files are rejected before Step One. No pipeline stage runs for empty input.
