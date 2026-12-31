<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->
# Cypher Fuck Me (CFM)

**A Rust-first, intentionally lossy data-transformation CLI.**

> Status: V1 implementation and platform acceptance are complete. Phases 1–5 are complete; cross-platform release automation is prepared for Cargo version 0.1.0. The public GitHub Release will be published when the matching v0.1.0 tag is pushed. V2 remains frozen.

CFM V1 accepts direct text or one arbitrary file. It transforms the selected input bytes through six defined stages and writes one BLAKE3-256 digest to a file with the .cypherfuckme extension.

CFM is deliberately **non-reversible**. It is not encryption, compression, or a secure data-protection mechanism.

## Current implementation status

- Cargo package and Rust module layout have been created.
- `rand`, `blake3`, and `ctrlc` dependencies are declared and used by the source implementation.
- V1 command parsing supports the approved `text` and `file` command forms. `--output` is required and accepts either a file path or a directory destination.
- Text input is prepared as UTF-8 bytes.
- Individual files are preflighted as readable/non-empty, then read as raw bytes in cancellable 64 KiB chunks after progress starts. Zero-byte files are rejected before progress.
- Production random sampling uses the approved `rand` crate; tests can inject scripted random values.
- All six transformation stages and BLAKE3-256 digest generation are implemented. Step One includes exact fast-forwards for alternating cycles and the pathological alternating-prefix/zero-pair suffix sequence.
- Cross-platform acceptance passed with 53 unit tests on both platforms, 23 integration tests on Ubuntu, and 22 integration tests on Windows. Coverage includes deterministic algorithm vectors, optimized-vs-naive Step One equivalence, cancellation, BLAKE3, text/file modes, binary source preservation, Unicode/space and relative paths, default output names, all collision branches and collision races, retry limits/progress restart, help/version, permissions, and large inputs.
- Output path normalization, parent-directory creation, collision-safe writing, digest serialization, and interactive collision prompts are implemented.
- A fixed-width 20-character progress renderer reports two-decimal percentages and supports Unicode/ASCII display. It starts before full input materialization, advances equally across the six algorithm stages, and reaches 100% only after output writing and permission application.
- The engine exposes completion callbacks for its six algorithm stages, connected to the V1 progress renderer.
- A maximum of two complete attempts is enforced. A retry re-prepares the input, rechecks the output path/collision, restarts progress at zero, and runs the complete transformation with a fresh random source.
- Ctrl+C is registered through a signal handler. The engine checks the cancellation flag between stages and inside the iterative/digit-processing stages; interactive input is polled through a worker channel so cancellation remains responsive while waiting for a line. Cancellation exits with code 1 and does not offer retry.
- Unix output permissions are set to 0644. Windows output ACLs grant the creating account read/write/delete and Everyone read-only access.
- GitHub Actions passed formatting, compilation, all tests, Clippy with warnings denied, optimized release builds, and Linux/Windows archive plus SHA-256 smoke tests on both platforms.

## Version scope

| Capability | V1 | V2 |
|---|---:|---:|
| Direct text input | Yes | Yes |
| One arbitrary file, raw bytes | Yes | Yes |
| One directory input | No | Frozen |
| Recursive nested-directory traversal | No | Frozen |
| Directory contents aggregated into one byte stream | No | Frozen |
| One final output file per operation | Yes | Yes |
| Output extension | .cypherfuckme | .cypherfuckme |

V2 directory processing creates **one output file for the entire selected directory tree**. It does not create one output per source file and does not reproduce the source directory tree in the output location.

## Transformation pipeline

1. **Input bytes:** text is encoded as UTF-8; files are read as raw bytes. Every byte represents exactly eight logical bits.
2. **Step One — run transformation:** maximal runs of identical bits are each reduced to one bit. One random iteration count N is selected uniformly from floor(B/2) through B, inclusive, where B is the original bit count, and reused for every pass.
3. **Step Two — binary to decimal:** split into groups of up to eight bits, convert each group to decimal, and concatenate without separators. Do not pad a short final group.
4. **Step Three — groups of three:** split the decimal string into groups of up to three digits. Divide each complete three-digit group by four using integer division; leave a final one- or two-digit group unchanged.
5. **Step Four — digit replacement:** replace each digit with a uniformly selected digit from 1 through 9 that differs from the original.
6. **Step Five — random operation:** independently select one of six equally likely operations for each digit: keep, lowercase mapping, uppercase mapping, hexadecimal addition, delete, or prime replacement.
7. **Step Six — digest:** hash the exact UTF-8 bytes of the Step Five string with BLAKE3-256. The output is 64 lowercase hexadecimal characters.

See [Algorithm Specification](docs/ALGORITHM_SPECIFICATION.md) for the normative rules.

## Step Five mappings

- Lowercase: 1→a through 9→i.
- Uppercase: 1→A through 9→I.
- Hex addition: add a uniformly selected hexadecimal value 0–F to the digit's numeric value; encode the sum as exactly two uppercase hexadecimal characters (7 + 4 = 11 decimal = 0B).
- Prime replacement: 1→7, 2→13, 3→17, 4→19, 5→23, 6→29, 7→31, 8→37, 9→41.

## CLI contract

Help and version:

~~~powershell
cypherfuckme --help
cypherfuckme --version
~~~

Text mode:

~~~powershell
cypherfuckme text "hello hh19>/+" --output "result.cypherfuckme"
~~~

File mode:

~~~powershell
cypherfuckme file "C:\path\image.png" --output "C:\results\image.cypherfuckme"
~~~

Output directory mode (V1): pass an existing directory, or a not-yet-existing directory with a trailing separator, as the required `--output` value. Text mode then uses `output.cypherfuckme`; file mode uses the source filename with its extension replaced.

V1 text and file command parsing, input preparation, random sampling, digest transformation, progress, retry, cancellation, output collision handling, output-directory defaults, and output permissions are implemented. V1 acceptance work is continuing: deterministic edge-case coverage, full CLI collision/retry/cancellation coverage, and platform verification are being expanded. V2 is frozen; its existing experimental folder code is not part of the current acceptance target.

## Randomness

CFM uses the Rust rand crate. It does not use a crate named random and does not implement a custom PRNG for V1. Production sampling uses inclusive ranges; deterministic scripted sampling is available to tests. See [Random Engine](docs/RANDOM_ENGINE.md).

## Output and safety rules

- The final output contains only the 64-character lowercase BLAKE3-256 digest.
- The extension is always .cypherfuckme. If a supplied output name has another extension, that extension is replaced.
- Existing output files are never overwritten.
- Collision choices are Choose another location, Skip, or Rename. Rename offers Custom Name and Fast Rename; Fast Rename uses the first free numeric suffix such as (1), (2), and so on.
- Output directories are created and collisions are resolved before progress begins.
- Empty text and zero-byte files are rejected before the progress bar starts. For valid V1 inputs, the bar starts before full input materialization; it remains at 0% during input reading, advances equally across the six algorithm stages to 99.99%, and reaches 100% only after the output is written and permissions are applied.
- Relative output paths resolve from the process Current Working Directory.
- Original input files are never modified.
- Empty text, zero-byte V1 files, and empty aggregate V2 input are rejected before progress begins.
- On processing failure, the user can retry once; retry revalidates/re-reads inputs and restarts the entire operation with fresh random values. A second failure stops automatically.
- Ctrl+C cancels without retry and returns exit code 1.
- Terminal interaction is English-only. Success, error, warning, and information messages use semantic colors only when supported, with plain-text fallback.

## V2 directory contract (frozen; no active implementation work)

- Traverse recursively in filesystem enumeration order.
- Process hidden files.
- Ignore empty directories and zero-byte files.
- Follow only symbolic links whose canonical targets remain inside the selected input directory.
- Skip external symbolic links and symbolic-link loops.
- Process a file again when it is reached through a separate internal symbolic-link path; do not deduplicate by file identity.
- Concatenate eligible file raw bytes directly, without names, paths, metadata, headers, or separators.
- Exclude the output directory from traversal using canonical paths.
- Skip directories that remain inaccessible during traversal.
- If a file-processing operation fails, stop the whole directory operation and apply the V1 retry policy.
- Output is one file named after the input directory by default, placed in the Current Working Directory unless --output supplies another destination.

The existing V2 rules are recorded in [V2 Directory Specification](docs/V2_DIRECTORY_SPECIFICATION.md). They are intentionally out of scope until V1 is complete.

## V1 release packages

The V1 release workflow is prepared for version-matched tags (the `v` prefix plus the Cargo package version). The current Cargo version is `0.1.0`, so the matching release tag is `v0.1.0`. It runs the full validation matrix and creates:

- Linux x86_64: `cypherfuckme-linux-x86_64.tar.gz`
- Windows x86_64: `cypherfuckme-windows-x86_64.zip`
- A SHA-256 checksum file for each package.

Each package contains the executable, README, and MIT license. The release workflow verifies both checksums before publishing. No V1 release is published until the matching version tag is pushed.

## Build and test

Requires a stable Rust toolchain with Cargo (Rust 2024 edition support).

~~~bash
cargo build --release --locked
cargo test --all-targets --locked
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
~~~

The release executable is produced under `target/release/` (`cypherfuckme.exe` on Windows). GitHub Actions runs the same validation gates on Ubuntu and Windows, then smoke-tests each platform archive and its SHA-256 checksum.

## Documentation

- [Vision](docs/VISION.md)
- [Master Plan](docs/MASTER_PLAN.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Algorithm Specification](docs/ALGORITHM_SPECIFICATION.md)
- [Random Engine](docs/RANDOM_ENGINE.md)
- [CLI Specification](docs/CLI_SPECIFICATION.md)
- [Input / Output Specification](docs/INPUT_OUTPUT_SPECIFICATION.md)
- [V2 Directory Specification](docs/V2_DIRECTORY_SPECIFICATION.md)
- [Project Structure](docs/PROJECT_STRUCTURE.md)
- [Roadmap](docs/ROADMAP.md)
- [Technical Decisions](docs/TECHNICAL_DECISIONS.md)
- [Testing Strategy](docs/TESTING_STRATEGY.md)
- [Contributing](CONTRIBUTING.md)

## License

This project is licensed under the [MIT License](LICENSE).

## Copyright

Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
