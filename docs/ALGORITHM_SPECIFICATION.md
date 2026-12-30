<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Algorithm Specification

This document records the current agreed pipeline. Open decisions are explicitly marked and must be resolved before implementation.

## Input byte stream

- Text mode: encode the supplied text as UTF-8 bytes.
- File mode: read the file's raw bytes without interpreting its format.
- Every byte has a logical eight-bit binary representation.
- Concatenate all bits in byte order with no spaces, separators, or line breaks.

Let the original bit stream be (X_0), and let (B) be its original bit length.

## Step One — run transformation

Process the input bit stream from left to right, identifying **maximal runs** of identical bits. Each run is replaced by exactly one bit. Newly produced bits are not reprocessed during the same iteration.

For a run of zeroes of length (n):
- If (n) is even, output `0`.
- If (n) is odd, output `1`.

For a run of ones of length (n):
- If (n) is prime, output `1`.
- Otherwise, output `0`.
- Under the standard mathematical definition, 1 is not prime.

One complete pass transforms (X_i) into (X_{i+1}).

### Iteration count

Choose one random integer (N) once, inclusively from:

[
N in [lfloor B/2 floor, B]
]

Use this same (N) for the entire Step One execution. Apply the transformation exactly (N) times:

[
X_{i+1} = StepOne(X_i), quad i=0,ldots,N-1
]

The bound is based on the original bit length (B), not on the shrinking intermediate length. Do not stop early merely because the stream becomes short.

**Open:** behavior for (B=0) must be decided before implementation.

## Step Two — binary to decimal

- Split the Step One result from left to right into consecutive groups of at most eight bits.
- Convert each group from base 2 to its base-10 integer representation.
- Do not pad a final group shorter than eight bits.
- Concatenate decimal representations directly, with no separators.

Example:

`01000001 | 01000010 | 111` becomes `65`, `66`, `7`, then `65667`.

## Step Three — three-digit groups divided by four

- Split the Step Two decimal digit string into consecutive groups of up to three characters.
- For each complete three-digit group, parse its value and perform integer division by four; discard the remainder.
- If the final group contains one or two digits, leave it unchanged.
- Concatenate the resulting strings without separators.

Example:

`65667123456` → `656 | 671 | 234 | 56` → `164 | 167 | 58 | 56` → `1641675856`.

## Step Four — random digit replacement

For every digit (d) in the Step Three result:
1. Generate a random decimal digit from 1 through 9, inclusive.
2. If it equals (d), draw again.
3. Replace (d) with the first generated digit that differs from (d).

Consequences:
- An input digit 0 is always replaced.
- Inputs 1–9 are replaced by a different digit in 1–9.
- No digit is retained by this step.

## Step Five — per-digit randomized operation

For each digit in the Step Four result, independently choose exactly one operation:

1. **Keep:** leave the digit unchanged.
2. **Lowercase letter:** map rank 1–9 to `a`–`i`.
3. **Uppercase letter:** map rank 1–9 to `A`–`I`.
4. **Hexadecimal addition:** generate a hexadecimal value from `0` through `F` and add its numeric value to the digit's numeric value. The output encoding of the sum is **not yet specified**.
5. **Delete:** emit nothing for that digit.
6. **Prime by rank:** replace ranks 1–9 with the corresponding primes beginning at 7: 1→7, 2→13, 3→17, 4→19, 5→23, 6→29, 7→31, 8→37, 9→41. This mapping is the current mathematical interpretation and requires confirmation before implementation.

The resulting sequence is a string. Its length may change because deletion emits no character and the prime/hex operations may emit multiple characters depending on the final encoding.

**Open:** operation-selection probabilities are not defined. Do not assume uniform selection without approval.

## Step Six — BLAKE3

- Hash the complete Step Five result.
- The proposed digest is BLAKE3-256 (32 bytes).
- Encode the digest as lowercase hexadecimal, producing 64 hexadecimal characters.
- The digest text is the final artifact content.

The exact bytes supplied to BLAKE3 must be the UTF-8 encoding of the Step Five string unless the specification is deliberately revised.

## Output

For file mode, write the digest to a new file named:

`[original filename].cypherfuckme`

The original file must remain unchanged.

**Open:** text-mode output naming, destination path, collision policy, and empty-input behavior are pending.

## Lossiness and determinism

The pipeline is intentionally lossy. It is not possible to reconstruct the original data from the final digest.

BLAKE3 is deterministic for identical input bytes. However, the earlier random stages mean separate executions of the same source input may produce different Step Five strings and digests. Reproducibility policy depends on the RNG contract.
