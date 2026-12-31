<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Testing Strategy

This document defines the automated and platform-acceptance tests required before implementation can be accepted. GitHub Actions runs formatting, compilation, the complete test suite, Clippy, and an optimized release build on Ubuntu and Windows.

## Existing automated coverage

- Deterministic tests cover bit conversion, exact run mappings, Step One iteration-count reuse, alternating-cycle parity, zero-pair suffix fast-forward, exhaustive optimized-vs-naive Step One equivalence for short streams, Step Two leading-zero/short groups, Step Three boundary groups, Step Four all digit values and redraw behavior, Step Five all mappings and hexadecimal boundaries, primality, cancellation inside large stages, and BLAKE3 known vectors.
- Production RNG smoke tests verify inclusive range bounds and singleton ranges; the implementation uses rand 0.9 inclusive random_range sampling.
- Input tests cover UTF-8 preparation, raw file bytes, and empty-input rejection.
- Output tests cover extension normalization, digest validation, exact serialization, collision safety, and Unix permission bits; Windows CI executes the Windows ACL path.
- Directory unit tests cover recursive raw-byte aggregation, hidden files, empty-file skipping, empty-tree rejection, internal/external/broken symbolic links, loops, duplicate link targets, output exclusion, inaccessible-directory skipping, file-read failure, source preservation, and cancellation.
- V2 folder CLI integration tests cover one final digest, nested tree input, default and explicit output paths, extension normalization, nested output creation, empty input without progress, collision Skip without progress/no overwrite, full-operation retry, Linux sudo relaunch and original UID/GID restoration, folder Ctrl+C, and cleanup after output permission failure.
- Privilege tests cover writable-tree preflight, Windows UAC argument quoting, PowerShell apostrophe escaping, and extraction of the original-user SID from the elevated child arguments. Windows CLI integration tests verify that the forwarded SID is used to create the output ACL.
- V1 CLI integration tests cover text mode, Unicode text, binary file mode/source preservation, empty text and zero-byte file rejection before progress, directory-based default filenames, nested output directory creation and failure, Unicode/space paths, relative paths, every collision branch, the preflight/write collision race, custom-name fallback, progress completion, skip behavior, retry revalidation and 0%-restart/100%-completion, automatic stop after the second failure, Unix Ctrl+C while waiting for input, help/version, and large alternating input.
- GitHub Actions runs formatting, compilation, all unit/integration tests, Clippy with warnings denied, optimized release builds, and platform archive/checksum smoke tests on Ubuntu and Windows.
- Latest accepted cross-platform baseline (2026-12-31, commit `1c88fc2c2852406119e18dff754518f1df56946e`): Ubuntu passed 70 unit tests, 23 V1 CLI tests, and 10 V2 CLI tests; Windows passed 70 unit tests, 22 V1 CLI tests, and 8 V2 CLI tests. Unix-only sudo, Ctrl+C, and ownership-failure tests are excluded on Windows. Formatting, Clippy, optimized release builds, and Windows package smoke tests passed.
- Every subsequent change must pass both matrix jobs before it is accepted.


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

## V2 directory traversal and aggregation (implemented; continue regression coverage)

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

## V1 output permissions

- Output is created by the invoking process identity without elevation.
- Linux output mode is 0644; the invoking user owns the file.
- Windows ACL grants the creating account read/write/delete and Everyone read-only access.
- Output can be opened and read without elevation.
- Linux deletion behavior is tested through parent-directory permissions, not incorrectly inferred from file mode bits alone.
- Windows ACL behavior is inspected and verified on the Windows CI runner.

## V2 privilege and ownership tests (automated coverage passed; interactive UAC risk accepted by owner)

- Linux CI verifies a permission-denied nested directory triggers sudo relaunch, processing completes, and output UID/GID return to the original invoking user.
- Linux CI verifies output permission failure removes the partial result.
- Windows CI verifies V2 output ACL application, original-user SID discovery and selection, and UAC argument/PowerShell quoting helpers.
- The project owner explicitly accepted proceeding without an interactive Windows UAC acceptance/refusal run. This is an owner-approved risk acceptance, not evidence that the interactive procedure was executed. The [Windows UAC Acceptance Test](WINDOWS_UAC_ACCEPTANCE.md) remains available for subsequent manual validation.

## Retry, cancellation, and progress

- First failure offers Retry or Exit.
- Retry reruns the full operation, revalidates, rescans/re-reads/reaggregates, and uses fresh random values.
- Maximum attempts is two; second failure stops automatically.
- Ctrl+C cancels immediately without retry and exits 1.
- Success exits 0.
- Progress appears even for fast operations.
- Progress is one 20-character line, two decimal places, Unicode/ASCII fallback, instant updates, and no step label.
- Progress starts after input/output preflight and before full V1 input materialization.
- Input materialization occurs at 0%; six algorithm stages advance equally to 99.99%; output write/permission application completes the bar at 100%.
- Empty text and zero-byte files are rejected before progress begins.
- V2 global progress covers permission preflight, recursive traversal, cancellable file reads/aggregation, all six stages, and final output writing. Empty effective input and collision Skip do not start a progress bar.
- Success retains 100%; failure ends/hides the active bar; retry starts at 0%; skip has no bar.

## Testability requirements

Inject deterministic random sources. Keep algorithm tests independent from terminal rendering, filesystem traversal, privilege elevation, and output ACL tests. Use platform-specific integration tests for symbolic links and permissions.
