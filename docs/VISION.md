<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Vision

## Purpose

Cypher Fuck Me (CFM) is a terminal-first Rust application for transforming text and individual files through a defined, intentionally lossy pipeline and writing a compact BLAKE3 digest to a `.cypherfuckme` output file.

## Product principles

1. **Explicit inputs:** the user chooses text mode or file mode.
2. **Byte correctness:** file inputs are processed as raw bytes; text inputs use UTF-8 encoding.
3. **Defined stages:** each algorithm stage has a separate contract.
4. **Lossy by design:** recovering the original content is explicitly out of scope.
5. **Small initial footprint:** Rust CLI first; no desktop interface in V1.
6. **Versioned scope:** individual files in V1; directory recursion in V2.
7. **Honest security claims:** the tool must never be described as encryption or as a secure integrity/authentication mechanism for arbitrary data.

## Non-goals

- Reconstructing the original input.
- Encrypting or decrypting data.
- Replacing BLAKE3, SHA-2, password hashing, or authenticated encryption.
- A GUI in the initial release.
- Directory traversal in V1.
- Guaranteeing identical output across separate executions when random stages are independently randomized.

## Success criteria for V1

- A user can submit text or one file through the documented CLI.
- The input is converted to the specified logical bit stream.
- Every pipeline stage follows the approved specification.
- Randomness behavior is explicitly specified and testable.
- The final digest is a 64-character BLAKE3 hexadecimal string.
- File output uses the agreed `.cypherfuckme` naming rule.
- Errors are clear, and original input files are never modified.
