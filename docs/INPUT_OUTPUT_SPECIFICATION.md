<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Input / Output Specification

## Supported V1 input forms

### Text

- Accept direct literal text through the `text` command.
- Encode the supplied text as UTF-8 bytes.
- Process those bytes using the same pipeline as file input.
- Reject an empty text value.

### Individual file

- Accept any file extension and file type.
- Read raw file bytes; do not parse or decode the file format.
- Preserve byte order exactly when constructing the logical bit stream.
- Never alter the source file.
- Reject a file with a size of zero bytes.

## Logical binary representation

Each input byte is interpreted as exactly eight bits. Bits are concatenated in input order with no separators. This is the logical representation; an implementation may use an efficient internal representation as long as it is semantically identical.

## Output path

- The user supplies the output path using the required `--output` option in both text and file modes.
- Extension: `.cypherfuckme`.
- Content: BLAKE3-256 digest encoded as 64 lowercase hexadecimal characters.
- The user may choose the output filename and directory.
- The implementation must validate that the destination can be written.

Examples:

```powershell
cypherfuckme text "hello" --output "result.cypherfuckme"
cypherfuckme file "C:\\path\\photo.png" --output "C:\\results\\photo.png.cypherfuckme"
```

## Existing output path

If the requested output already exists, the user must choose one of the following:

- **Overwrite:** replace the existing file only after explicit confirmation.
- **Skip:** perform no write and leave the existing file untouched.
- **Rename:** generate the next available numbered filename, such as `result (1).cypherfuckme`, then increment the number until an unused path is found. Never overwrite an existing candidate.

The collision policy must be implemented safely so a file created between the existence check and write is not unintentionally overwritten.

## Output content and source preservation

- Write only the final 64-character lowercase BLAKE3-256 hexadecimal digest.
- Do not append explanatory text or a newline unless explicitly specified by the final serialization contract.
- The original input file remains unchanged.
- Atomic-write behavior and metadata/permission policy are implementation details still to be specified.

## V2 directory behavior

Directory input is deferred. Before V2, decide:
- One output per file versus one aggregate directory artifact.
- Whether relative directory structure is mirrored.
- Handling of empty directories.
- Symlinks and filesystem boundaries.
- Hidden/system files.
- Permission failures and partial completion.
- Filename collisions and deterministic traversal order.
