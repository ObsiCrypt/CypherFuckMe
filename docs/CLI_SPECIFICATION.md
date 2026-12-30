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
cypherfuckme text "hello hh19>/+"
```

The argument is treated as literal text and encoded as UTF-8 before processing.

### File input

```powershell
cypherfuckme file "C:\path\image.png"
```

The path identifies one file. The file is read as raw bytes regardless of its extension or file format.

## Explicit mode selection

The user must choose `text` or `file`. V1 does not attempt to guess whether an argument is a path or text.

## Planned command behavior

- Validate that the required argument is present.
- Reject invalid or inaccessible file paths with a clear error.
- Never modify the input file.
- Run the complete transformation pipeline.
- Write the resulting digest to a `.cypherfuckme` file.
- Return a non-zero process exit code on failure.

## CLI details pending

- Exact argument parser and syntax for optional output path.
- Text output filename.
- Default output directory.
- Overwrite/collision behavior.
- Whether stdin and piped input will be supported.
- Quiet/verbose modes and structured logging.
- Maximum input size and resource-limit options.

## V2

Directory input and recursive traversal are deferred to V2. No directory command is part of V1.
