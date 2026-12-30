<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# CLI Specification

## Interface

The initial product is a terminal command-line application named `cypherfuckme`.

## V1 commands

### Text input

```powershell
cypherfuckme text "hello hh19>/+" --output "result.cypherfuckme"
```

The argument is treated as literal text and encoded as UTF-8 before processing. The `--output` option is required to specify the result path.

### File input

```powershell
cypherfuckme file "C:\\path\\image.png" --output "C:\\results\\image.cypherfuckme"
```

The path identifies one file. The file is read as raw bytes regardless of extension or file format. The `--output` option is required to specify the result path.

## Explicit mode selection

The user must choose `text` or `file`. V1 does not guess whether an argument is a path or text.

## Validation and processing

- Validate that the required input and `--output` arguments are present.
- Reject empty text and zero-byte files with a clear error.
- Reject invalid or inaccessible file paths.
- Never modify the input file.
- Run the complete transformation pipeline.
- Write the BLAKE3 digest to the specified output path.
- Return a non-zero process exit code on failure.

## Output collision interaction

If the requested output path already exists, do not silently overwrite it. Present these choices:

1. **Overwrite:** replace the existing output file after explicit user selection.
2. **Skip:** do not write an output and finish without modifying the existing file.
3. **Rename:** write to the next available numbered filename, preserving the extension. Example: `result.cypherfuckme`, `result (1).cypherfuckme`, `result (2).cypherfuckme`.

Rename must check candidate paths and must never overwrite an existing file.

## CLI details deferred

- Exact prompt wording and non-interactive flags for collision handling.
- Default output directory when a relative output path is supplied.
- Whether stdin and piped input will be supported.
- Quiet/verbose modes and structured logging.
- Maximum input size and resource-limit options.

## V2

Directory input and recursive traversal are deferred to V2. No directory command is part of V1.
