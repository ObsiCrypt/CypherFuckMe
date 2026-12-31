<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Testing Strategy

This document defines the automated and platform-acceptance tests required before implementation can be accepted. GitHub Actions runs formatting, compilation, the complete test suite, and Clippy on Ubuntu and Windows.

## Existing automated coverage

- Deterministic tests cover bit conversion, one-pass run reduction, Step One iteration-count reuse, Step Two short groups, Step Three grouping/division, Step Four redraw behavior, Step Five operations, primality, and BLAKE3 output.
- Input tests cover UTF-8 preparation, raw file bytes, and empty-input rejection.
- Output tests cover extension normalization, digest validation, exact serialization, collision safety, and Unix permission bits; Windows CI executes the Windows ACL path.
- Directory unit tests cover recursive raw-byte aggregation, hidden files, empty-file skipping, empty-tree rejection, internal/external symbolic links, loops, duplicate link targets, and output exclusion on Unix.
- V1 CLI integration tests cover text mode, binary file mode/source preservation, empty text rejection, and collision Skip.
- The complete suite has passed on both Ubuntu and Windows in the latest completed CI baseline. Additional changes must pass the same checks.


## Random engine

- Step One selects exactly one N in inclusive floor(B/2)..=B and reuses it.
- Step Four samples only 1–9 and redraws on equality.
- Step Five operation selection samples 1–6 uniformly and independently per digit.
- Hex addition samples 0–15.
- Inject deterministic RNG/scripted values for unit tests; do not make deterministic test behavior the production default.
- A retry creates fresh random choices.

## Algorithm stages

### Step One
- Zero-run lengths: even and odd.
- One-run lengths: prime and non-prime, including 1.
- Alternating and mixed runs.
- Maximal runs are computed from the pass input.
- Generated bits are not reprocessed in the same pass.
- The fixed iteration count is honored even when the stream becomes short.

### Step Two
- Exact 8-bit groups and multiple full groups.
- Final groups of 1–7 bits.
- Leading zeroes and no final padding.

### Step Three
- Complete three-digit groups, divisible and non-divisible values.
- One- and two-digit final groups.
- Concatenation without separators.

### Step Four
- Every source digit 0–9.
- Generator returns original digit and must redraw.
- Output always 1–9 and differs from source digit.

### Step Five
- All six operations for every input digit 1–9.
- Lowercase/uppercase rank mappings.
- Hex boundaries 0 and F, including sums above 15.
- Exactly two uppercase hexadecimal characters.
- Prime mapping for ranks 1–9.
- Deletion and variable output length.
- Uniform operation selection.

### Step Six
- BLAKE3 known vectors.
- Exactly 32 digest bytes and 64 lowercase hexadecimal characters.
- Hash exact UTF-8 bytes of the Step Five string.

## V1 CLI and I/O

- Text mode with ASCII and Unicode.
- File mode with arbitrary binary data and arbitrary extension.
- Empty text and zero-byte file rejection before progress.
- Paths containing spaces and non-ASCII characters.
- Missing/unreadable input.
- Output extension append/replace behavior.
- Relative paths resolve from Current Working Directory.
- Missing nested output directories are created.
- Collision menu: choose another location, skip, rename.
- No overwrite in any collision branch.
- Custom-name collision automatically falls back to Fast Rename.
- Numeric suffix increments and never replaces an existing candidate.
- Source file is unchanged.
- Output content is exactly the digest serialization.

## V2 directory traversal and aggregation

- Single directory input.
- Recursive nested directories at arbitrary depth.
- Filesystem enumeration order is preserved.
- Hidden files are included.
- Empty directories are ignored.
- Zero-byte files are ignored.
- All-empty tree is rejected before progress and creates no output.
- Multiple files are concatenated as raw bytes with no separator or metadata.
- Aggregate is passed through the algorithm exactly once.
- One final output file is produced.
- No per-file outputs or directory-tree mirroring.
- Output directory nested inside input is excluded using canonical paths.
- Internal symbolic links are followed.
- External symbolic links are skipped.
- Symbolic-link loops are detected and skipped.
- Duplicate file targets reached by different paths are processed more than once.
- Inaccessible directories are skipped.
- File-processing failure aborts the complete folder operation.

## Permissions

- Preflight detects whether elevation is required.
- Elevation request occurs once before processing.
- User refusal or elevation failure aborts immediately with exit code 1 and no retry.
- Elevated privileges persist until process exit.
- Output ownership is assigned to the original invoking user.
- Owner receives read/write/delete control; other users receive read-only access.
- Output can be opened by the ordinary user without elevation.
- Linux deletion behavior is tested through parent-directory permissions, not incorrectly inferred from file mode bits alone.
- Windows ACL behavior matches the specified owner/other-user policy.

## Retry, cancellation, and progress

- First failure offers Retry or Exit.
- Retry reruns the full operation, revalidates, rescans/re-reads/reaggregates, and uses fresh random values.
- Maximum attempts is two; second failure stops automatically.
- Ctrl+C cancels immediately without retry and exits 1.
- Success exits 0.
- Progress appears even for fast operations.
- Progress is one 20-character line, two decimal places, Unicode/ASCII fallback, instant updates, and no step label.
- Progress includes input preparation/read, transformation, and output write.
- V2 uses one global bar for the entire folder operation.
- Success retains 100%; failure ends/hides the active bar; retry starts at 0%; skip has no bar.

## Testability requirements

Inject deterministic random sources. Keep algorithm tests independent from terminal rendering, filesystem traversal, privilege elevation, and output ACL tests. Use platform-specific integration tests for symbolic links and permissions.
