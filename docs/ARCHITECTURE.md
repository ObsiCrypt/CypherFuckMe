<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Architecture

## Architectural style

CFM is a modular Rust CLI. The processing pipeline is separated from command parsing, input acquisition, randomness, and output writing.

## Logical flow

```text
CLI
 ├── Text Input ── UTF-8 encoding ─┐
 └── File Input ── raw bytes ─────┤
                                  v
                         Logical bit stream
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
```

## Component responsibilities

- **CLI:** parse the `text` and `file` subcommands, validate arguments, and report errors.
- **Input layer:** convert text to UTF-8 bytes or read a file as raw bytes.
- **Pipeline engine:** execute Steps One through Six in order; do not mix CLI concerns into algorithm code.
- **Random engine:** provide the random decisions required by Steps One, Four, and Five. Its contract is pending closure.
- **Digest layer:** compute BLAKE3 over the exact Step Five output bytes.
- **Output layer:** write the digest text to the selected output path without modifying the source.

## Data model

The input begins as bytes. The algorithm specification describes the intermediate binary and decimal stages as strings/sequences. An implementation may use efficient byte- or bit-oriented representations instead of allocating a textual string of zeroes and ones, provided that it produces exactly the same logical results.

Step Five produces a string that may contain digits, Latin letters, or other symbols depending on the final definition of the hexadecimal-add operation. Step Six hashes the UTF-8 bytes of that exact string unless a different byte encoding is explicitly approved.

## Error boundaries

Errors should be surfaced with stage context. Expected categories include invalid CLI arguments, unreadable input, empty input (policy pending), RNG failure, transformation resource exhaustion, digest failure, and output write failure.

## Safety and integrity

- Never overwrite or mutate the input file.
- Avoid silently truncating input.
- Do not claim that a digest makes the pipeline reversible or confidential.
- Define atomic output writing and collision handling before implementation.
