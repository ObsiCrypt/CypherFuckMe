<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Technical Decisions

Accepted decisions form the current contract. V2 inherits V1 behavior for shared concerns unless a V2-specific decision below explicitly specializes it.

| ID | Topic | Accepted decision |
|---|---|---|
| CFM-001 | Project name | Cypher Fuck Me (CFM) |
| CFM-002 | Output extension | .cypherfuckme |
| CFM-003 | Language | Rust |
| CFM-004 | Interface | Terminal CLI |
| CFM-005 | V1 inputs | Direct text and one arbitrary individual file |
| CFM-006 | V2 input | One directory per operation, recursively traversed |
| CFM-007 | File input | Raw bytes, independent of file format |
| CFM-008 | Text input | UTF-8 bytes |
| CFM-009 | Step One count | Select one uniform N in inclusive floor(B/2)..=B and reuse for every pass |
| CFM-010 | Step Two | Groups of up to 8 bits; no padding of final group |
| CFM-011 | Step Three | Groups of 3 digits; complete groups integer-divided by 4; short final group unchanged |
| CFM-012 | Step Four | Replace each digit with a different uniform digit 1–9 |
| CFM-013 | Step Five | Six operations selected independently and uniformly using 1–6 |
| CFM-014 | Step Six | BLAKE3-256, 64 lowercase hexadecimal characters |
| CFM-015 | Recoverability | Original input recovery is not supported |
| CFM-016 | License | MIT |
| CFM-017 | Copyright | ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki) |
| CFM-018 | Hex-add encoding | Add random hex value 0–F and encode sum as exactly two uppercase hex characters |
| CFM-019 | Prime mapping | 1→7, 2→13, 3→17, 4→19, 5→23, 6→29, 7→31, 8→37, 9→41 |
| CFM-020 | Step Five distribution | Each of six operations has probability 1/6 per digit |
| CFM-021 | RNG library | Use Rust rand crate; no crate named random; no custom PRNG for V1 |
| CFM-022 | Empty V1 input | Reject empty text and zero-byte individual files |
| CFM-023 | V1 output path | Use the V1 --output contract |
| CFM-024 | Extension normalization | Always append or force .cypherfuckme; replace any other extension |
| CFM-025 | Collision policy | Choose another location, Skip, or Rename; never overwrite |
| CFM-026 | Step Five hash input | Exact UTF-8 bytes of Step Five string |
| CFM-027 | Step Four sampling | Uniform 1–9; redraw on equality |
| CFM-028 | Step One sampling | Uniform floor(B/2)..=B, selected once |
| CFM-029 | Collision prompt | A Choose another location; B Skip; C Rename |
| CFM-030 | Rename modes | Custom Name or Fast Rename; a colliding custom name falls back automatically to Fast Rename |
| CFM-031 | Fast Rename | First free numeric suffix in parentheses: (1), (2), etc. |
| CFM-032 | Relative paths | Resolve relative output paths from Current Working Directory |
| CFM-033 | Output directories | Create missing output directories, including nested paths; fail clearly if creation fails |
| CFM-034 | V1 text default name | output.cypherfuckme |
| CFM-035 | V1 file default name | Source filename with extension replaced by .cypherfuckme |
| CFM-036 | V2 default name/location | Input directory name plus .cypherfuckme in Current Working Directory |
| CFM-037 | Success report | Keep progress at 100%; show V1 success message and full output path |
| CFM-038 | Retry | Maximum two attempts; retry the entire operation with fresh random values |
| CFM-039 | Retry validation | Revalidate inputs/output, recreate missing output directory, recheck collision, restart progress at 0% |
| CFM-040 | Cancellation | Ctrl+C immediately cancels, prints Operation cancelled by user., exits 1, and does not retry |
| CFM-041 | Exit codes | 0 success; 1 failure or cancellation |
| CFM-042 | Interactive input | Case-insensitive single-character menu choice; trim whitespace; invalid/empty input re-prompts |
| CFM-043 | Terminal language | All terminal prompts and messages are English |
| CFM-044 | Terminal colors | Green success, red error, yellow warning, cyan information; plain-text fallback |
| CFM-045 | Progress display | One 20-character bar, two-decimal percentage, Unicode/ASCII fallback, one-line carriage-return updates |
| CFM-046 | Progress behavior | Always display, instant updates, no step label, retain 100% on success, hide on failure, restart at 0% on retry |
| CFM-047 | Progress scope | Include input preparation/read, algorithm, and output writing; V2 uses one global bar for the complete folder operation |
| CFM-048 | V2 traversal order | Filesystem enumeration order; no alphabetical or random sorting |
| CFM-049 | V2 recursion | Traverse all nested directories recursively |
| CFM-050 | Empty directories | Ignore; do not reproduce them |
| CFM-051 | Hidden files | Process hidden files like ordinary files |
| CFM-052 | V2 symbolic links | Follow only links whose canonical targets remain within the canonical input root |
| CFM-053 | Symbolic-link loops | Detect and skip the loop-causing link; continue |
| CFM-054 | External symbolic links | Ignore links resolving outside the input root |
| CFM-055 | Duplicate link targets | Process each encountered path independently; do not deduplicate by file identity |
| CFM-056 | V2 output model | Aggregate all eligible file bytes and produce one output file for the entire directory tree |
| CFM-057 | Aggregation | Direct raw-byte concatenation in filesystem order; no separators or metadata |
| CFM-058 | Empty V2 files | Ignore zero-byte files; reject if aggregate is empty |
| CFM-059 | V2 output content | Same V1 algorithm and 64-character lowercase BLAKE3 output |
| CFM-060 | V2 output tree | Flat single-file result; do not mirror directories or emit per-file outputs |
| CFM-061 | V2 output exclusion | Exclude output directory using canonical path, including internal symlink access |
| CFM-062 | V2 permission preflight | Request Administrator/Root once before processing if required |
| CFM-063 | Elevation refusal | Display error and exit immediately with code 1; no retry or partial continuation |
| CFM-064 | Elevated scope | Retain full elevated process privileges until exit; scope is not limited to input/output paths |
| CFM-065 | Inaccessible directories | Skip directories still inaccessible during traversal and continue |
| CFM-066 | File-processing failure | Stop the whole folder operation and use the V1 full-operation retry policy |
| CFM-067 | Output ownership | Original invoking user owns output, even when processing is elevated |
| CFM-068 | Output access | Owner has read/write/delete control; other users read-only; output opens without elevation |
| CFM-069 | V2 output default | Current Working Directory; input directory basename |
| CFM-070 | V2 command | folder subcommand |
| CFM-071 | Post-write verification | No additional digest verification after successful output write |
| CFM-072 | Folder success summary | Same V1 success message and full path; no separate file-count/byte-count summary |
| CFM-073 | V1 output directory | An existing directory, or a path ending in a directory separator, receives the mode-specific default filename |
| CFM-074 | CLI metadata | --help/-h displays unified V2 text/file/folder usage; --version/-V displays the package version; both exit 0 |
| CFM-075 | Unified V2 product | V2 is the single current product and includes all V1 text/file capabilities plus folder/tree processing; users install and use V2 only |
| CFM-076 | Historical V1 release | Keep the published V1 tag and release as immutable history; do not require users to install it separately when using V2 |
| CFM-077 | Stage diagnostics | Print each stage's deterministic input/result to the terminal in development tests; do not expose intermediate stage traces in normal production output |
| CFM-078 | README timing | Rewrite the root README as the unified V2 guide only after all V2 implementation and acceptance phases pass |

## Supersession and interpretation

- The final collision policy (CFM-025 and CFM-029 through CFM-031) supersedes any earlier draft that offered Overwrite.
- The final V2 aggregation model (CFM-056 through CFM-060) supersedes earlier draft language about per-file output files, flat output directories, or mirroring source folders.
- The final output ownership decision (CFM-067 and CFM-068) means the original invoking user owns the output; it is not left owned by root merely because elevation was used.
- V1 decisions automatically apply to V2 for shared behavior unless a V2-specific decision explicitly states otherwise.
- CFM-075 through CFM-078 record the unified V2 product direction and the user's staged development/testing sequence.

## Implementation details and remaining technical work

Resolved in the current implementation:
- RNG: rand 0.9; production sampling uses rand::rng().random_range(low..=high).
- CLI parsing: implemented with the Rust standard library; no external parser crate is required.
- Collision-safe output creation: OpenOptions::create_new(true) prevents replacement of an existing file. A failed partial write is removed.
- Unix output permissions: explicitly set to 0644 after creation.
- Windows output permissions: the Windows inbox whoami and icacls utilities identify the creating account and apply read/write/delete access for that account plus read-only access for Everyone.
- Terminal colors: emitted only when the selected output stream is a terminal and ANSI support is available; NO_COLOR and TERM=dumb force plain text.
- Dependency resolution: Cargo.lock is committed and CI uses --locked.
- Step One alternating streams are fast-forwarded through their exact two-state complement cycle. The pathological alternating-prefix/zero-pair suffix trajectory is also fast-forwarded algebraically. Exhaustive short-stream tests compare both optimizations with naive repeated passes.
- V1 file input is opened and its first byte checked before progress to reject empty/unreadable inputs. Remaining bytes are read in cancellable 64 KiB chunks after the bar starts.
- V1 text materialization begins after the bar starts. Progress remains at 0% during input materialization, advances equally across six algorithm stages to 99.99%, and reaches 100% only after the output write and permissions succeed.
- V1 help/version flags are handled without entering the processing pipeline.
- V2 folder input is validated for non-empty effective content before progress, then recursively collected as raw bytes in filesystem order with hidden files included, empty files ignored, and canonical output-directory exclusion.
- V2 directory traversal and file reads are cancellable; file reads use 64 KiB chunks and remain within the single global progress lifecycle.
- V2 permission preflight checks the input tree and output-parent writability. Windows requests elevation through UAC; Linux relaunches through sudo. Refusal exits without retry.
- V2 folder output restores the original Linux invoking user's UID/GID from sudo's SUDO_UID/SUDO_GID and applies the documented 0644 mode. On Windows, the parent captures the original user's SID before UAC, passes it to the elevated child, and the output ACL grants that SID read/write/delete even if different administrator credentials were supplied. V1 output remains on its frozen path.
- The unified CLI help now documents text, file, and folder commands. V2 end-to-end folder tests cover default/explicit outputs, extension normalization, empty input, collision Skip, and full-operation retry.
- Latest cross-platform CI on 2026-12-31 commit `1c88fc2c2852406119e18dff754518f1df56946e`: Ubuntu 70 unit + 23 V1 CLI + 10 V2 CLI tests passed; Windows 70 unit + 22 V1 CLI + 8 V2 CLI tests passed. Formatting, Clippy, optimized release builds, and Windows package smoke tests passed on both platforms.

Phase 12 release preparation:
- The project owner accepted proceeding without an interactive Windows UAC acceptance/refusal run. This is an explicit risk acceptance, not evidence that the manual procedure was executed; [the UAC acceptance procedure](WINDOWS_UAC_ACCEPTANCE.md) remains available.
- The unified V2 README and V2 release workflow are prepared on the V2 branch.
- The package version is set to 0.2.0. The V1 historical workflow remains pinned to tag v0.1.0; V2 release automation is scoped to v0.2.x.
- Final cross-platform CI, merge to main, tag creation, publication, and release-asset verification remain.

## V1 progress lifecycle

- Validate non-empty input and preflight the output destination before progress begins.
- Start the 20-character bar at 0% before full text/file input materialization.
- Keep the bar at 0% while the remaining input bytes are read/prepared; no separate percentage weight is assigned to I/O.
- Advance by approximately one sixth after each completed algorithm stage, reaching 99.99% after Step Six.
- Write the digest while the bar remains at 99.99%; display 100% only after the output write and permission application succeed.
- This preserves the approved equal weighting of the six algorithm stages without inventing separate input/output percentage weights.
- V2 uses the same single global progress bar, extended to cover permission preflight, traversal, file reading/aggregation, all six stages, and final output writing.
