<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->

# Cypher Fuck Me (CFM)

**A Rust-first, intentionally lossy data-transformation CLI for text, individual files, and complete directory trees.**

[![Latest Release](https://img.shields.io/github/v/release/ObsiCrypt/CypherFuckMe)](https://github.com/ObsiCrypt/CypherFuckMe/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust CI](https://github.com/ObsiCrypt/CypherFuckMe/actions/workflows/rust-ci.yml/badge.svg)](https://github.com/ObsiCrypt/CypherFuckMe/actions/workflows/rust-ci.yml)

CFM processes input bytes through a six-stage transformation pipeline and writes one 64-character lowercase BLAKE3-256 digest to a `.cypherfuckme` file.

- **Current product line:** V2 (unified)
- **Release target:** Windows x86_64 and Linux x86_64
- **Interface:** terminal / command line (CLI)
- **Implementation:** Rust 2024

> **Important:** CFM is intentionally lossy and non-reversible. It is not encryption, compression, file recovery, anonymization, or a security mechanism. Never use it to protect passwords, private keys, confidential documents, or other secrets. The original input cannot be reconstructed from the output.

## Contents

- [What CFM does](#what-cfm-does)
- [Download and install](#download-and-install)
- [Quick start](#quick-start)
- [Commands](#commands)
- [Folder processing](#folder-processing)
- [Transformation pipeline](#transformation-pipeline)
- [Output and retry behavior](#output-and-retry-behavior)
- [Build from source](#build-from-source)
- [Documentation](#documentation)
- [Version history](#version-history)

## What CFM does

| Command | Input | Result |
|---|---|---|
| `text` | One literal text value | One `.cypherfuckme` file |
| `file` | One file of any format, read as raw bytes | One `.cypherfuckme` file |
| `folder` | One directory, including nested directories | One `.cypherfuckme` file for the complete tree |

CFM never modifies, renames, or deletes source inputs. File and folder modes do not parse source formats: they read bytes.

## Download and install

Download the latest V2 package from **[GitHub Releases](https://github.com/ObsiCrypt/CypherFuckMe/releases/latest)**. Choose the archive matching your operating system:

| Platform | Package |
|---|---|
| Windows 64-bit | `cypherfuckme-windows-x86_64.zip` |
| Linux 64-bit | `cypherfuckme-linux-x86_64.tar.gz` |

Verify the downloaded archive against its accompanying `.sha256` file before extracting it.

### Windows

1. Download and extract `cypherfuckme-windows-x86_64.zip`.
2. Open PowerShell in the extracted folder (File Explorer address bar → type `powershell`).
3. Verify:

```powershell
.\cypherfuckme.exe --version
.\cypherfuckme.exe --help
```

The release is a portable executable. Rust, Cargo, and a separate runtime are not required.

### Linux

1. Download the Linux archive.
2. Extract it to a user-owned directory:

```bash
mkdir -p "$HOME/.local/opt/cypherfuckme"
tar -xzf cypherfuckme-linux-x86_64.tar.gz -C "$HOME/.local/opt/cypherfuckme"
chmod +x "$HOME/.local/opt/cypherfuckme/cypherfuckme"
```

3. Verify:

```bash
"$HOME/.local/opt/cypherfuckme/cypherfuckme" --version
"$HOME/.local/opt/cypherfuckme/cypherfuckme" --help
```

No Rust toolchain is required when using the prebuilt release.

## Quick start

Run the executable from its extracted directory, or use its full path.

### Windows PowerShell

Transform text:

```powershell
.\cypherfuckme.exe text "Hello World" --output "hello-result.cypherfuckme"
```

Transform one file:

```powershell
.\cypherfuckme.exe file "C:\Users\YourName\Documents\photo.png" --output "C:\Users\YourName\Documents\photo-result.cypherfuckme"
```

Transform a directory tree:

```powershell
.\cypherfuckme.exe folder "C:\Users\YourName\Projects\MyProject"
```

Choose a folder output destination explicitly:

```powershell
.\cypherfuckme.exe folder "C:\Users\YourName\Projects\MyProject" --output "C:\Results\MyProject.cypherfuckme"
```

### Linux

```bash
./cypherfuckme text "Hello World" --output "hello-result.cypherfuckme"
./cypherfuckme file "/home/user/Documents/photo.png" --output "/home/user/Documents/photo-result.cypherfuckme"
./cypherfuckme folder "/home/user/Projects/MyProject"
./cypherfuckme folder "/home/user/Projects/MyProject" --output "/home/user/Results/MyProject.cypherfuckme"
```

If installed under `$HOME/.local/opt/cypherfuckme`, replace `./cypherfuckme` with the full executable path shown in the Linux installation instructions.

## Commands

```text
cypherfuckme text <text> --output <path>
cypherfuckme file <input-file> --output <path>
cypherfuckme folder <input-directory> [--output <path>]
cypherfuckme --help
cypherfuckme --version
```

- **text:** the text argument is literal and encoded as UTF-8. Empty text is rejected. `--output` is required.
- **file:** reads one file as raw bytes, regardless of extension. Empty files are rejected. `--output` is required.
- **folder:** recursively processes one directory tree. `--output` is optional; by default, CFM writes an output named after the input directory in the current working directory.
- **help/version:** display usage or the package version and exit successfully.

On Windows PowerShell, prefix an executable in the current directory with `./` in Unix-like shells or, in PowerShell, use ` .\cypherfuckme.exe ` without the surrounding spaces.

## Folder processing

Folder mode creates one aggregate input stream from eligible files in filesystem enumeration order, then runs the six-stage algorithm exactly once.

- Traverses nested directories recursively.
- Includes hidden files.
- Ignores empty directories and zero-byte files.
- Concatenates raw file bytes directly, without separators, filenames, paths, or metadata.
- Follows only symbolic links whose canonical targets remain inside the selected input root; skips external links and loop-causing links.
- Does not deduplicate repeated encounters through internal links.
- Excludes the output directory from traversal, including canonical paths reached through internal links.
- Produces one flat output file; it does not mirror the directory tree or create per-file outputs.
- Skips directories that remain inaccessible after the permission attempt. A non-skippable file-processing failure fails the complete operation.

If permissions require elevation, CFM explicitly requests Administrator approval on Windows or sudo/Root on Linux. It does not silently elevate. If elevation is declined or fails, the operation exits with code 1 and does not continue with partial access. Folder output permissions are restored for the original invoking user.

## Transformation pipeline

Every input mode uses the same six-stage pipeline:

1. **Step One:** transform maximal runs of identical bits using the defined run rules and selected iteration count.
2. **Step Two:** convert groups of up to eight bits to decimal and concatenate without padding.
3. **Step Three:** divide complete three-digit groups by four using integer division; preserve a final one- or two-digit group.
4. **Step Four:** replace each digit with a randomly selected digit from 1 through 9 that differs from the original.
5. **Step Five:** independently apply one of six defined random operations to each digit.
6. **Step Six:** hash the exact UTF-8 bytes of the Step Five result with BLAKE3-256.

The output contains exactly 64 lowercase hexadecimal characters. Full normative rules are in the [Algorithm Specification](docs/ALGORITHM_SPECIFICATION.md).

## Output and retry behavior

- The output extension is always `.cypherfuckme`; another extension is replaced.
- Missing output parent directories are created automatically.
- Existing output files are never overwritten. CFM offers the established choose-location, skip, and rename choices.
- Progress is one global terminal bar. Folder mode includes permission preflight, traversal, reading/aggregation, all six stages, and output writing.
- A successful operation reaches 100% only after output writing and permission application succeed.
- A first processing failure offers Retry or Exit. Retry restarts the entire operation: revalidate, rescan, reread, reaggregate, and use fresh random values. There are at most two attempts.
- Ctrl+C cancels immediately; cancellation does not offer Retry.
- Exit code 0 means success (including an explicit skip); exit code 1 means failure or cancellation.

## Build from source

Requirements: Git and a stable Rust toolchain with Cargo supporting Rust 2024.

```bash
git clone https://github.com/ObsiCrypt/CypherFuckMe.git
cd CypherFuckMe
cargo fmt --all -- --check
cargo check --all-targets --locked
cargo test --all-targets --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

Executable paths:

- Windows: `target\release\cypherfuckme.exe`
- Linux: `target/release/cypherfuckme`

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
- [Windows UAC Acceptance Procedure](docs/WINDOWS_UAC_ACCEPTANCE.md)
- [Contributing](CONTRIBUTING.md)

## Version history

- **V2:** unified current product; includes all V1 text/file capabilities and adds recursive folder processing.
- **V1 `v0.1.0`:** historical release retained unchanged: [release page](https://github.com/ObsiCrypt/CypherFuckMe/releases/tag/v0.1.0).

CFM is distributed under the [MIT License](LICENSE).

Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
