<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Input / Output Specification

## V1 input

### Text
- Accept literal text through the text command.
- Encode supplied text as UTF-8 bytes.
- Reject empty text before the progress bar starts.

### Individual file
- Accept any file type and extension.
- Read raw bytes without parsing or decoding the format.
- Preserve byte order.
- Never modify the source file.
- Reject a zero-byte file before the progress bar starts.

## V2 directory input

V2 accepts one directory per operation. See V2_DIRECTORY_SPECIFICATION.md for traversal and aggregation rules.

Eligible file contents are read as raw bytes and concatenated directly in filesystem enumeration order. No filenames, paths, metadata, lengths, separators, headers, or padding are inserted. The aggregate is processed once by the same six-stage algorithm as V1.

Zero-byte files are ignored. If no bytes remain after collection, reject the operation with:

~~~text
Empty input is not allowed.
~~~

No output file is created and no progress bar starts for empty effective input.

## Output serialization

- Extension: .cypherfuckme.
- Content: exactly 64 lowercase hexadecimal characters representing the BLAKE3-256 digest.
- Do not include source names, paths, metadata, headers, separators, or explanatory text.
- No post-write digest recomputation or verification is required.
- One output file is produced per operation, including one output for an entire V2 directory tree.

## Output path and naming

- Relative paths resolve from the Current Working Directory from which CFM was launched.
- Create missing output directories, including nested directories.
- If directory creation fails because of permission denial, disk error, or invalid path, show a clear error and stop the operation.
- If the destination directory already exists, use it without asking.
- Always force the .cypherfuckme extension: append it when no extension is supplied; replace any other extension.
- V1 text default filename: output.cypherfuckme.
- V1 file default filename: source filename with its extension replaced by .cypherfuckme.
- V2 folder default filename: input directory name with .cypherfuckme.
- V2 default output directory: Current Working Directory.
- A user-supplied --output destination overrides the applicable default.

## Collision policy

Never overwrite an existing file. If the output file exists, show the V1 interactive menu:
- Choose another location.
- Skip.
- Rename, then choose Custom Name or Fast Rename.

Custom Name accepts a filename only in the same output directory. If it collides, automatically use Fast Rename. Fast Rename selects the first unused numeric suffix, starting at (1). Every result keeps .cypherfuckme.

The same policy applies to the single aggregate V2 output file.

## Output permissions

The output file is owned by the original user who launched CFM, not by the elevated root/administrator identity used internally.

- Owner: read, write, and delete control.
- Other users: read-only.
- Linux: set ownership and file permissions so the invoking user owns the output and can read/write it; other users receive read permission only. Deletion is governed by containing-directory permissions, so file mode alone must not be represented as controlling deletion.
- Windows: the invoking user owns the file and receives read/write/delete permissions; other users receive read-only permissions.
- Opening and reading the output must not require administrator/root privileges.

## Source preservation

V1 source files and V2 source directory contents are read-only inputs. CFM must never modify, rename, delete, or overwrite source inputs.
