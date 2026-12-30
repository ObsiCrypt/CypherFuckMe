<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Algorithm Specification

This document is normative for the six-stage transformation pipeline shared by V1 and V2.

## Input byte stream

- Text input is encoded as UTF-8 bytes.
- Individual-file input is read as raw bytes.
- V2 directory input is formed by concatenating eligible file raw bytes in filesystem enumeration order, with no separators or metadata.
- Every input byte represents exactly eight logical bits.
- Bits are logically concatenated in input order without spaces, separators, or line breaks.

Let the original bit stream be X0 and let B be its original bit length.

## Step One — run transformation

Process the current bit stream from left to right. Identify maximal runs of identical bits. Replace every run with exactly one bit. Bits emitted during a pass are not reprocessed until the next pass.

For a zero-run of length n:
- Even n → output 0.
- Odd n → output 1.

For a one-run of length n:
- Prime n → output 1.
- Non-prime n → output 0.
- Under the standard mathematical definition, 1 is not prime.

### Iteration count

Select one integer N uniformly at random from the inclusive range:

~~~text
floor(B / 2) <= N <= B
~~~

Select N once and reuse it for all Step One passes. The bounds are based on original bit length B, not the shrinking intermediate length.

~~~text
X(i+1) = StepOne(X(i)), for i = 0 .. N-1
~~~

Do not stop early if the result becomes one bit. Empty input is rejected before Step One.

## Step Two — binary to decimal

- Split the Step One result into consecutive groups of up to eight bits.
- Convert each group from base 2 to its base-10 integer representation.
- Do not pad a final group shorter than eight bits.
- Concatenate decimal representations directly, without separators.

Example: 01000001 | 01000010 | 111 → 65 | 66 | 7 → 65667.

## Step Three — three-digit groups divided by four

- Split the Step Two decimal digit string from left to right into groups of up to three characters.
- For every complete three-digit group, parse its integer value and perform integer division by four; discard the remainder.
- Leave a final one- or two-digit group unchanged.
- Concatenate results without separators.

Example: 65667123456 → 656 | 671 | 234 | 56 → 164 | 167 | 58 | 56 → 1641675856.

## Step Four — random digit replacement

For each digit d:
1. Generate an integer uniformly from 1 through 9, inclusive.
2. If it equals d, generate again.
3. Replace d with the first generated value that differs from d.

Zero is always replaced. Digits 1–9 are replaced by a different digit in 1–9.

## Step Five — per-digit randomized operation

For every Step Four digit, independently generate an integer uniformly from 1 through 6, inclusive.

| Random value | Operation | Rule |
|---:|---|---|
| 1 | Keep | Emit the digit unchanged. |
| 2 | Lowercase | Map ranks 1–9 to a–i. |
| 3 | Uppercase | Map ranks 1–9 to A–I. |
| 4 | Hex addition | Generate a hexadecimal value 0–F, add its numeric value to the digit, then encode the sum as exactly two uppercase hexadecimal characters. |
| 5 | Delete | Emit nothing. |
| 6 | Prime by rank | Map 1→7, 2→13, 3→17, 4→19, 5→23, 6→29, 7→31, 8→37, 9→41. |

Hex-add examples:
- 7 + 4 = 11 decimal → 0B.
- 3 + A = 13 decimal → 0D.
- 9 + F = 24 decimal → 18.

Each operation has probability 1/6 per digit. Step Five output length may change because deletion emits no character and some replacements emit multiple characters.

## Step Six — BLAKE3

- Encode the complete Step Five string as UTF-8.
- Hash those exact bytes with BLAKE3-256.
- Encode the 32-byte digest as exactly 64 lowercase hexadecimal characters.
- The 64-character string is the complete output content.

No additional header, source metadata, filename, path, or separator is included in the digest output file.

## Lossiness and determinism

The transformation is intentionally lossy; original input recovery is not supported. BLAKE3 is deterministic for identical Step Five bytes, but randomized earlier stages mean separate executions of the same input may produce different final digests.

## Empty input

- V1 rejects empty text and zero-byte individual files.
- V2 ignores zero-byte files during collection, then rejects the aggregate if no bytes remain.
- No algorithm stage or progress bar starts for an empty effective input.
