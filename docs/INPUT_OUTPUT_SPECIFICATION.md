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
- V1 requires --output for both text and file commands.
- If the supplied V1 --output path is an existing directory, the default filename is used inside it.
- A trailing path separator explicitly marks a directory destination even when that directory does not yet exist; missing directories are created.
- V1 text default filename: output.cypherfuckme.
- V1 file default filename: source filename with its extension replaced by .cypherfuckme.
- If --output identifies a file path rather than a directory, that requested filename is used and its extension is forced to .cypherfuckme.
- V2 folder mode accepts an optional `--output`. If omitted, the output basename is the selected input directory name and the destination is the process Current Working Directory.

## Collision policy

Never overwrite an existing file. If the output file exists, show the V1 interactive menu:
- Choose another location.
- Skip.
- Rename, then choose Custom Name or Fast Rename.

Custom Name accepts a filename only in the same output directory. If it collides, automatically use Fast Rename. Fast Rename selects the first unused numeric suffix, starting at (1). Every result keeps .cypherfuckme.

The same policy applies to the single aggregate V2 output file.

## Output permissions

For V1, output is created by the invoking process identity and does not require elevation.

- Owner: read, write, and delete control.
- Other users: read-only.
- Linux: set file mode to 0644 after creation. The process user owns the file. Deletion is governed by containing-directory permissions, so file mode alone must not be represented as controlling deletion.
- Windows: use the Windows inbox whoami and icacls utilities to grant the creating account read/write/delete and Everyone read-only access.
- Opening and reading the output must not require administrator/root privileges.

V2 folder mode preserves the original invoking user's ownership after elevation:
- Linux: sudo supplies SUDO_UID and SUDO_GID; after creating the result as Root, CFM restores those numeric owner/group IDs and keeps mode 0644.
- Windows: CFM captures the original invoking user's SID before UAC and passes it to the elevated child. The output ACL grants that original SID read/write/delete and Everyone read-only access, even if UAC is completed using a different administrator account. If the process was already elevated without a relaunch, whoami identifies the current account.
- The V2 folder output helper is separate from the frozen V1 write path.
- Automated Linux CI exercises sudo relaunch and UID/GID restoration. Windows CI validates ACL application, original-user SID forwarding, and UAC argument-quoting helpers. The project owner accepted proceeding without an interactive UAC acceptance/refusal run; the documented procedure remains available for later validation.

## Source preservation

V1 source files and V2 source directory contents are read-only inputs. CFM must never modify, rename, delete, or overwrite source inputs.
