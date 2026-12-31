<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# V2 Directory Specification

**Implementation status:** folder aggregation, recursive tree behavior, permission preflight, Linux sudo relaunch/ownership restoration, global progress, and final output handling are implemented; automated CI passes on Ubuntu and Windows. The project owner accepted proceeding without the interactive Windows UAC acceptance/refusal run. That risk acceptance is not evidence of an executed interactive test; the procedure remains available for later validation.

This document defines V2 folder behavior. Any behavior shared with V1 inherits the exact V1 contract unless this document explicitly defines a directory-specific rule.

## Command and input scope

~~~powershell
cypherfuckme folder "C:\MyProject" --output "C:\Results\MyProject.cypherfuckme"
~~~

- One input directory per operation.
- The user may omit --output.
- If --output is omitted, use the process Current Working Directory and the input directory's name as the output basename.
- The final extension is always .cypherfuckme.
- The operation produces one output file for the entire directory tree.

## Recursive traversal

- Traverse the selected input directory recursively, including nested directories at every depth.
- Enumerate entries in filesystem order. Do not sort alphabetically and do not randomize traversal.
- Process hidden files like ordinary files.
- Ignore empty directories. Do not reproduce directory structure in the output.
- Do not create one output per source file.
- Do not store original filenames, paths, directory names, or metadata in the output.

## Symbolic links

- Follow symbolic links only when the resolved canonical target is inside the canonical root of the selected input directory.
- Ignore links whose canonical target is outside the selected input directory.
- Detect symbolic-link loops and skip the link that would create the loop; continue processing other entries.
- If the same file is encountered through its normal path and again through an internal symbolic link, process both encounters. Do not deduplicate by file identity.
- Apply canonical-path checks when determining whether a link is internal or external.
- The output directory is excluded from traversal using canonical paths, including when reached through an internal symbolic link.

## File collection and aggregation

- Read each eligible file as raw bytes, regardless of extension or format.
- Ignore zero-byte files and continue.
- Concatenate each eligible file's bytes directly after the preceding file's bytes in filesystem enumeration order.
- Insert no separator, delimiter, filename, path, metadata, header, length prefix, or padding between files.
- Duplicate encounters caused by internal symbolic links contribute their bytes again.
- The aggregate is passed through the V1 six-stage algorithm exactly once.
- The output contains only the final 64-character lowercase BLAKE3-256 hexadecimal digest.

If no bytes remain after collection, reject the operation with Empty input is not allowed., create no output file, and do not start the progress bar.

## Output location and collision

- Default output directory: Current Working Directory.
- Default basename: selected input directory name.
- The user may override the output destination with --output.
- Create missing output directories automatically.
- Apply the exact V1 collision menu. Never overwrite.
- If the output directory is inside the input directory, exclude it from traversal by canonical path.

## Permissions and privilege elevation

Before directory processing begins, perform a permission preflight. If elevated privileges are required to access the selected input tree or perform the requested operation:
- Request elevation once before processing starts.
- Windows uses an Administrator elevation request; Linux uses Root/sudo elevation.
- Do not silently elevate.
- If the user refuses or elevation fails, display a clear error and exit immediately with exit code 1. Do not offer Retry and do not continue with a partial permission set.
- If accepted, the process retains elevated privileges until it exits.
- The selected elevated process scope is not restricted to the input and output directories. This is a high-privilege operation and must be treated as security-sensitive.

The final output must nevertheless be owned by the original user who launched CFM. That user receives read/write/delete control; other users receive read-only access. Opening the output must not require elevation.

If a directory remains inaccessible during traversal even after the elevation attempt, skip that directory and continue. A file-processing failure that is not an explicitly skippable directory traversal error fails the entire folder operation and invokes the V1 retry policy.

## Failure and retry

- A file read, transformation, or output-write failure stops the entire directory operation.
- Apply the V1 retry behavior: first failure offers Retry or Exit; at most two full attempts.
- Retry revalidates the operation, rechecks output collisions, rescans the complete directory tree, rereads and reaggregates all eligible file bytes, reruns all six stages, and writes a new output.
- Every retry uses fresh random values and starts the global progress bar at 0%.
- After a second failed attempt, stop automatically.
- Ctrl+C cancels immediately and exits with code 1; no retry is offered.

## Progress

Use the same single global progress bar as V1. It covers the complete folder operation: permission preflight, traversal, file reading and byte aggregation, all six transformation stages, and output writing. All V1 display, width, percentage, terminal fallback, update, completion, and retry rules apply. There is no per-file progress bar.

## Success

On success, show the same V1 success message and full output path. Do not add a separate summary of file counts or aggregate byte counts.
