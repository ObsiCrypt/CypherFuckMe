<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# CLI Specification

## Application

The initial interface is a terminal command-line application named cypherfuckme. Terminal messages and prompts are English-only.

## V1 commands

Text input:

~~~powershell
cypherfuckme text "hello hh19>/+" --output "result.cypherfuckme"
~~~

File input:

~~~powershell
cypherfuckme file "C:\path\image.png" --output "C:\results\image.cypherfuckme"
~~~

- Text mode treats the argument as literal text and encodes it as UTF-8.
- File mode treats the argument as one file path and reads raw bytes regardless of extension or format.
- The user explicitly chooses text or file. V1 does not auto-detect input type.
- The --output argument is required in both V1 modes. It may identify an output file path or an existing output directory. A trailing path separator marks a directory destination that does not yet exist. Directory destinations use `output.cypherfuckme` for text input and the source filename (with its extension replaced) for file input.

## V2 folder command (implemented)

~~~powershell
cypherfuckme folder "C:\MyProject" --output "C:\Results\MyProject.cypherfuckme"
~~~

- Accept exactly one input directory per operation.
- --output is optional for folder mode.
- If omitted, create the output in the process Current Working Directory and use the input directory's name with the .cypherfuckme extension.
- The entire eligible directory tree becomes one byte stream and one output file.
- Folder mode is part of the unified current V2 CLI; users do not install or invoke V1 separately.

## Help and version

- `cypherfuckme --help` and `cypherfuckme -h` display the unified text, file, and folder usage and exit 0.
- `cypherfuckme --version` and `cypherfuckme -V` display the package version and exit 0.

## Output naming

- The final extension is always .cypherfuckme.
- If the supplied output name has no extension, append .cypherfuckme.
- If it has another extension, replace that extension with .cypherfuckme.
- A changed extension is forced; it is not preserved as an additional suffix.
- Relative output paths resolve against the Current Working Directory.
- Create missing output directories, including nested directories. If creation fails, report a concise error and stop the operation.
- Existing output directories are used without a prompt.

V1 text/file output naming and V2 folder naming follow the detailed Input / Output Specification.

## Collision interaction

Never overwrite an existing output file. Present:

~~~text
Output file already exists.

[A] Choose another location
[B] Skip
[C] Rename

Choose an option:
~~~

- A — ask for and accept another output location; do not exit merely because the user chooses this option.
- B — display Operation skipped. and skip the operation.
- C — show Custom Name and Fast Rename.
- Custom Name accepts a filename only in the same output directory.
- If the custom name is already in use, automatically fall back to Fast Rename.
- Fast Rename chooses the first available suffix: name (1).cypherfuckme, name (2).cypherfuckme, and so on.
- Never provide an Overwrite option.
- The extension remains .cypherfuckme in every branch.
- V2 uses the same interactive collision policy as V1.

## Folder privilege preflight

- Check input-tree readability and output-parent writability before reading the tree.
- If elevation is required, explicitly request Administrator privileges on Windows or Root via sudo on Linux.
- Never elevate silently.
- If elevation is refused or fails, exit immediately with code 1; do not offer Retry and do not continue with partial access.
- Keep the elevated process alive until the operation exits.
- The final folder result must be accessible to the original invoking user without elevation. V1 text/file behavior remains unchanged.

## Interactive input rules

- Menu choices are letters where specified; input is case-insensitive.
- Ignore surrounding whitespace.
- Accept exactly one character for a one-letter choice; AB is invalid.
- Empty input is invalid and must be re-prompted.
- Invalid input displays Invalid choice. Please try again. and re-prompts.
- Ctrl+C immediately cancels and exits with Operation cancelled by user. No retry is offered for cancellation.

## Errors and retry

On an operation failure, display a concise error and the V1 retry menu:

~~~text
Operation failed.

Error: [Error details]

[A] Retry
[B] Exit

Choose an option:
~~~

- First failed attempt: Retry or Exit.
- Retry restarts the complete operation from the beginning with fresh random values.
- Maximum attempts: two.
- If the second attempt fails, show the final error and stop automatically.
- A retry revalidates input/output, rechecks collisions, and restarts progress at zero.
- A folder operation failure that is not an explicitly skippable traversal-directory error fails the entire folder operation.

## Exit codes

- 0: success.
- 1: failure or cancellation.

## Terminal colors

Use semantic colors only when supported: success green, error red, warning yellow, information cyan. Fall back to plain text when color is unsupported.

## Progress bar

Use the V1 progress-bar behavior for all modes, including V2 folder mode:
- One line, updated in place with carriage return.
- Fixed width of 20 characters.
- Percentage with two decimal places.
- Unicode blocks when supported; ASCII fallback otherwise.
- No current-step label.
- Display even for operations that complete in less than one second.
- Instant progress updates, with no smooth animation.
- Keep the completed bar visible at 100%, then print the success message and full output path.
- On failure, hide/terminate the active bar before displaying the error.
- Retry starts a new bar at 0%.
- Skipped operations do not show a progress bar.
- Empty effective input is rejected before the bar starts.
- Output collision is resolved before the bar starts.
- V1 starts the bar after non-empty/readable input and output-collision preflight, but before full text/file input materialization.
- The bar remains at 0% while input bytes are materialized; no separate I/O percentage weight is assigned.
- Each of the six algorithm stages advances the bar by approximately one sixth; Step Six completes at 99.99%.
- Output writing and permission application occur at 99.99%; only a successful completed output advances the bar to 100%.
- V2 starts the same global bar after output collision resolution. It covers permission preflight, recursive traversal, cancellable file reads and aggregation, all six algorithm stages, and final output writing. The bar remains at 0% during permission preflight and folder materialization.
- Empty effective folder input is detected before progress and rejected without a bar or output.
- A folder collision Skip is resolved before progress and displays no progress bar.
- If permission preflight requires elevation, clear the parent process bar before requesting UAC/sudo; the elevated child starts its own lifecycle at 0% after resolving the output collision.

## Success

After success, retain the completed 100% progress bar and show the V1 success message with the full output path. V2 does not add a separate file-count or byte-count summary.
