<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Architecture

## Architectural style

CFM is a modular Rust CLI. CLI parsing, input acquisition, directory traversal, aggregation, randomness, transformation, privilege handling, progress reporting, and output writing are separate responsibilities.

## Logical flow

~~~text
CLI
 ├── text input ── UTF-8 bytes ─────────────────────────────┐
 ├── file input ── raw bytes ───────────────────────────────┤
 └── folder input ── recursive traversal ── raw-byte join ─┤
                                                           v
                                                   Input byte stream
                                                           |
                                                     Logical bits
                                                           |
                                                       Step One
                                                           |
                                                       Step Two
                                                           |
                                                      Step Three
                                                           |
                                                       Step Four
                                                           |
                                                       Step Five
                                                           |
                                                   Step Six: BLAKE3
                                                           |
                                                     Output writer
                                                           |
                                                *.cypherfuckme
~~~

## Component responsibilities

- **CLI:** parse text, file, and folder commands; validate arguments; manage interactive prompts and exit codes.
- **Input layer:** encode text as UTF-8 and read individual files as raw bytes.
- **Directory collector (V2):** recursively enumerate entries in filesystem order, enforce canonical symbolic-link boundaries, skip loops and external links, ignore empty files/directories, skip inaccessible directories, and concatenate eligible raw bytes.
- **Permission manager (V2):** perform preflight and request elevation once when required; preserve the original invoking-user identity for output ownership.
- **Pipeline engine:** execute the six algorithm stages in order, once per input operation.
- **Random engine:** use the approved rand crate for all bounded random choices; support deterministic injection in tests.
- **Progress reporter:** display one V1-style progress bar for the complete operation.
- **Digest layer:** compute BLAKE3-256 over the exact UTF-8 bytes of the Step Five string.
- **Output layer:** normalize extension, resolve paths, create missing directories, handle collisions without overwrite, write the digest, and set output permissions.

## Data model

The logical input is a byte stream. Each byte contributes eight bits in original stream order. Implementations may use efficient byte/bit representations as long as they preserve the specified semantics.

V2 directory collection produces one aggregate byte stream. It does not retain filenames, paths, directory structure, or metadata in the algorithm input.

Step Five produces a string that may contain digits and Latin letters, with variable length. Step Six hashes the UTF-8 bytes of that exact string.

## Error boundaries

Expected failures include invalid CLI arguments, empty input, unreadable files, output path creation failure, output collision interaction, random source failure, transformation resource exhaustion, and output write failure.

V2 explicitly skips inaccessible directories and symbolic links outside the canonical input root or forming loops. A file-processing failure stops the full folder operation and uses the V1 retry policy. Refusal of requested privilege elevation aborts immediately without retry.

## Privilege boundary

V2 may request full Administrator/Root process privileges when preflight determines they are required. This is a high-risk capability. Elevation must be explicit, and output ownership must be restored to the original invoking user. Do not silently broaden privilege requests.

## Integrity and safety

- Never modify source inputs.
- Never overwrite an existing output.
- Do not claim reversibility, encryption, confidentiality, or authentication.
- Ensure canonical path checks prevent external symbolic-link traversal.
- Ensure the output directory is excluded from V2 input traversal.
