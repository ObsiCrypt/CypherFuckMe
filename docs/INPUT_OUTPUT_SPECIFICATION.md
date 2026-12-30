<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Input / Output Specification

## Supported V1 input forms

### Text

- A direct text argument.
- Encode it as UTF-8 bytes.
- Process the resulting bytes using the same pipeline as file input.

### Individual file

- Accept any file extension and file type.
- Read raw file bytes; do not parse or decode the file format.
- Preserve byte order exactly when constructing the logical bit stream.
- Never alter the source file.

## Logical binary representation

Each input byte is interpreted as exactly eight bits. Bits are concatenated in input order with no separators. This is the logical representation; an implementation may use an efficient internal representation as long as it is semantically identical.

## Output format

- Extension: `.cypherfuckme`.
- Content: BLAKE3-256 digest encoded as 64 lowercase hexadecimal characters.
- File-mode naming: append `.cypherfuckme` to the original filename, rather than replacing its original extension.

Example: `photo.png` becomes `photo.png.cypherfuckme`.

## V1 output rules not yet finalized

- Text-mode output name.
- Output destination.
- Behavior if the output path already exists.
- Atomic write strategy.
- File permissions and metadata policy.
- Empty text/file handling.
- Maximum file size and resource exhaustion behavior.

## V2 directory behavior

Directory input is deferred. The following must be decided before V2:
- One output per file versus one aggregate directory artifact.
- Whether relative directory structure is mirrored.
- Handling of empty directories.
- Symlinks and filesystem boundaries.
- Hidden/system files.
- Permission failures and partial completion.
- Filename collisions and deterministic ordering.
