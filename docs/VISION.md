<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Vision

## Purpose

Cypher Fuck Me (CFM) is a terminal-first Rust application for transforming text, individual files, and (in V2) complete directory trees through a defined, intentionally lossy pipeline. Each operation writes one BLAKE3-256 digest to a .cypherfuckme file.

## Product principles

1. **Explicit input modes:** the user selects text, file, or folder.
2. **Byte correctness:** text uses UTF-8; files are processed as raw bytes.
3. **Defined stages:** each transformation stage has a normative contract.
4. **Lossy by design:** recovering the original input is out of scope.
5. **Terminal first:** no GUI is part of the initial product scope.
6. **Versioned expansion:** V1 supports text and one file; V2 adds one directory tree aggregated into one output.
7. **Inherited behavior:** V2 reuses V1 behavior for shared CLI, algorithm, collision, retry, terminal, and progress concerns.
8. **Honest security claims:** CFM is not encryption and must not be presented as a confidentiality or authentication system.

## Non-goals

- Reconstructing original input.
- Encrypting or decrypting data.
- Replacing cryptographic hashing, password hashing, or authenticated encryption.
- A GUI in the initial release.
- Directory processing in V1.
- Guaranteeing identical output across separate executions when randomized stages are used.

## V1 success criteria

- Text and individual-file modes follow their explicit contracts.
- All six transformation stages follow the approved specification.
- Randomness is bounded, uniform where specified, and testable.
- Output is exactly 64 lowercase hexadecimal BLAKE3 characters.
- Collision handling never overwrites existing output.
- Errors, retries, cancellation, progress, and output paths match the CLI specification.

## V2 success criteria

- One selected directory is recursively traversed in filesystem order.
- Eligible file bytes are concatenated directly without metadata or separators.
- Hidden files are included; empty files/directories are ignored.
- Only internal symbolic links are followed; loops and external targets are skipped.
- The output directory is excluded from traversal using canonical paths.
- The aggregate runs through the exact V1 algorithm once.
- Exactly one .cypherfuckme output file is produced.
- Permission elevation and output access follow the V2 directory specification.
