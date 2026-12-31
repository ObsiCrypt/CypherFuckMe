<!--
Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
Project: Cypher Fuck Me (CFM)
-->

# Cypher Fuck Me (CFM)

**A Rust-first, intentionally lossy data-transformation CLI for text and files.**

[![Latest Release](https://img.shields.io/github/v/release/ObsiCrypt/CypherFuckMe)](https://github.com/ObsiCrypt/CypherFuckMe/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

CFM takes either a text value or one file, processes its bytes through a six-stage transformation pipeline, and writes a 64-character BLAKE3-256 digest to a `.cypherfuckme` output file.

- **Current stable version:** `v0.1.0`
- **Supported release platforms:** Windows x86_64 and Linux x86_64
- **Interface:** terminal / command line (CLI)
- **Dependencies for release binaries:** none to install separately

> **Important:** CFM is intentionally lossy and non-reversible. It is not encryption, compression, file recovery, or a security mechanism. Never use it to protect passwords, private keys, confidential documents, or other secrets. The original input cannot be reconstructed from the output.

---

## Contents

- [What CFM does](#what-cfm-does)
- [Download CFM](#download-cfm)
- [Fast installation — Windows](#fast-installation--windows)
- [Fast installation — Linux](#fast-installation--linux)
- [Quick start — Windows](#quick-start--windows)
- [Quick start — Linux](#quick-start--linux)
- [Commands and options](#commands-and-options)
- [What happens during an operation](#what-happens-during-an-operation)
- [Output behavior](#output-behavior)
- [Current version and scope](#current-version-and-scope)
- [Build from source](#build-from-source)
- [Project documentation](#project-documentation)
- [License and copyright](#license-and-copyright)

---

## What CFM does

CFM V1 supports two input modes:

| Mode | Input | Result |
|---|---|---|
| Text | Text supplied directly in the command | One `.cypherfuckme` output file |
| File | One file of any format, read as raw bytes | One `.cypherfuckme` output file |

File mode does not depend on the source file extension. It reads the file as bytes; it does not open, decode, preview, or preserve the original file format.

**Example:** a PNG, PDF, ZIP, or TXT file can be supplied to file mode. The result is a CFM output file, not a modified copy of the original file.

CFM does not modify or delete the source input.

---

## Download CFM

Download the package for your operating system from the official release:

**[Open CFM v0.1.0 — GitHub Releases](https://github.com/ObsiCrypt/CypherFuckMe/releases/tag/v0.1.0)**

| Operating system | Package | Checksum |
|---|---|---|
| Windows 64-bit | [Download ZIP](https://github.com/ObsiCrypt/CypherFuckMe/releases/download/v0.1.0/cypherfuckme-windows-x86_64.zip) | [SHA-256 file](https://github.com/ObsiCrypt/CypherFuckMe/releases/download/v0.1.0/cypherfuckme-windows-x86_64.zip.sha256) |
| Linux 64-bit | [Download TAR.GZ](https://github.com/ObsiCrypt/CypherFuckMe/releases/download/v0.1.0/cypherfuckme-linux-x86_64.tar.gz) | [SHA-256 file](https://github.com/ObsiCrypt/CypherFuckMe/releases/download/v0.1.0/cypherfuckme-linux-x86_64.tar.gz.sha256) |

Each archive contains the executable, this README, and the MIT license.

---

## Fast installation — Windows

**No Rust, Cargo, or separate runtime installation is required.** The Windows release is a portable command-line executable; it does not currently include a graphical installer or an `.msi` setup wizard.

1. Download [`cypherfuckme-windows-x86_64.zip`](https://github.com/ObsiCrypt/CypherFuckMe/releases/download/v0.1.0/cypherfuckme-windows-x86_64.zip).
2. Right-click the ZIP file and select **Extract All**.
3. Open the extracted `cypherfuckme-windows-x86_64` folder.
4. Open PowerShell in that folder:
   - Open the folder in File Explorer.
   - Click the address bar, type `powershell`, and press Enter.
5. Verify the executable:

```powershell
.\cypherfuckme.exe --version
```

Expected version:

```text
cypherfuckme 0.1.0
```

**Installation is complete.** You can use CFM directly from this folder. You do not need to move the executable or configure PATH.

### Optional — run CFM from any PowerShell folder

If you want to type `cypherfuckme.exe` without opening its installation folder:

1. Move the extracted folder to a permanent location, for example:

```text
%LOCALAPPDATA%\Programs\CypherFuckMe
```

2. Add that folder to your Windows **user PATH**:
   - Open Windows Settings and search for **Edit environment variables for your account**.
   - Select `Path` under User variables, then choose **Edit**.
   - Select **New** and add:

```text
%LOCALAPPDATA%\Programs\CypherFuckMe
```

3. Close and reopen PowerShell.
4. Verify:

```powershell
cypherfuckme.exe --version
```

---

## Fast installation — Linux

**No Rust, Cargo, or separate runtime installation is required** when using the prebuilt release.

1. Download [`cypherfuckme-linux-x86_64.tar.gz`](https://github.com/ObsiCrypt/CypherFuckMe/releases/download/v0.1.0/cypherfuckme-linux-x86_64.tar.gz).
2. Open a terminal in the download directory.
3. Extract the archive:

```bash
mkdir -p "$HOME/.local/opt/cypherfuckme"
tar -xzf cypherfuckme-linux-x86_64.tar.gz -C "$HOME/.local/opt/cypherfuckme"
```

4. Verify the executable:

```bash
chmod +x "$HOME/.local/opt/cypherfuckme/cypherfuckme"
"$HOME/.local/opt/cypherfuckme/cypherfuckme" --version
```

**Installation is complete.** You can run CFM using its full path.

### Optional — run CFM from any terminal directory

To make the short command `cypherfuckme` available:

```bash
mkdir -p "$HOME/.local/bin"
ln -sf "$HOME/.local/opt/cypherfuckme/cypherfuckme" "$HOME/.local/bin/cypherfuckme"
```

If `$HOME/.local/bin` is not already in your PATH, add this line to your shell profile (for example, `~/.bashrc`):

```bash
export PATH="$HOME/.local/bin:$PATH"
```

Reload the profile:

```bash
source ~/.bashrc
```

Then verify:

```bash
cypherfuckme --version
```

---

## Quick start — Windows

Run these examples in PowerShell from the folder containing `cypherfuckme.exe).

### 1. Transform text

```powershell
.\cypherfuckme.exe text "Hello World" --output "hello-result.cypherfuckme"
```

### 2. Transform one file

```powershell
.\cypherfuckme.exe file "C:\Users\YourName\Documents\photo.png" --output "C:\Users\YourName\Documents\photo-result.cypherfuckme"
```

### 3. Display help and version

```powershell
.\cypherfuckme.exe --help
.\cypherfuckme.exe --version
```

If you added CFM to PATH, use \`cypherfuckme.exe\` instead of the current-folder form \`.\cypherfuckme.exe\`.

---

## Quick start — Linux

If you followed the fast installation steps, run CFM using its full executable path.

### 1. Transform text

```bash
"$HOME/.local/opt/cypherfuckme/cypherfuckme" text "Hello World" --output "hello-result.cypherfuckme"
```

### 2. Transform one file

```bash
"$HOME/.local/opt/cypherfuckme/cypherfuckme" file "/home/user/Documents/photo.png" --output "/home/user/Documents/photo-result.cypherfuckme"
```

### 3. Display help and version

```bash
"$HOME/.local/opt/cypherfuckme/cypherfuckme" --help
"$HOME/.local/opt/cypherfuckme/cypherfuckme" --version
```

If you added `$HOME/.local/bin` to PATH, use the short command:

```bash
cypherfuckme --help
```

---

## Commands and options

The stable V1 CLI exposes these commands:

| Command | Purpose |
|---|---|
| `text` | Transform one literal text value |
| `file` | Transform one file as raw bytes |
| `--help`, `-h` | Display supported usage |
| `--version`, `-V` | Display the installed version |

### Text command

```text
cypherfuckme text <text> --output <path>
```

- The text argument is treated literally and encoded as UTF-8.
- `--output` is required.
- Empty text is rejected.

### File command

```text
cypherfuckme file <input-file> --output <path>
```

- Supply one input file.
- The file is read as raw bytes, regardless of its extension or format.
- `--output` is required.
- Empty files are rejected.

### Platform executable names

| Environment | Run the executable |
|---|---|
| Windows PowerShell, current folder | `.\cypherfuckme.exe` |
| Windows PowerShell, configured PATH | `cypherfuckme.exe` |
| Linux, current folder | `./cypherfuckme` |
| Linux, configured PATH | `cypherfuckme` |

The examples above use the correct executable name and invocation syntax for each operating system. On Windows, PowerShell does not automatically execute a program from the current directory without the `.` prefix.

---

## What happens during an operation

Every supported V1 operation follows the same six-stage pipeline:

1. **Input preparation:** text is encoded as UTF-8; a file is read as its original raw bytes.
2. **Step One — run transformation:** maximal runs of identical bits are reduced according to the defined run rules and repeated for the selected iteration count.
3. **Step Two — binary to decimal:** groups of up to eight bits are converted to decimal and concatenated without padding.
4. **Step Three — groups of three:** complete three-digit groups are divided by four using integer division; a final one- or two-digit group is left unchanged.
5. **Step Four — digit replacement:** every digit is replaced by a randomly selected digit from 1 through 9 that differs from the original.
6. **Step Five and Six — operation and digest:** one of six random operations is applied independently to each digit; BLAKE3-256 hashes the exact UTF-8 bytes of the Step Five result.

The output contains exactly **64 lowercase hexadecimal characters**.

For the normative algorithm rules, see [Algorithm Specification](docs/ALGORITHM_SPECIFICATION.md).

---

## Output behavior

- Every successful operation creates one `.cypherfuckme` file.
- If the supplied output name has another extension, CFM replaces it with `.cypherfuckme`.
- Missing parent directories are created automatically.
- Existing output files are never overwritten.
- If an output already exists, CFM offers the supported collision choices: choose another location, skip, or rename.
- Fast Rename selects the first available numeric suffix, such as `(1)`, `(2)`, and so on.
- The original input file is never modified.
- Progress is displayed in the terminal. A successful operation reaches 100% only after the output has been written and its permissions applied.
- A failed operation can be retried once. A retry restarts the complete operation, revalidates and rereads the input, and uses fresh random values.
- Ctrl+C cancels the operation. Cancellation does not offer a retry.

---

## Current version and scope

### Stable in V1

- Direct text input.
- One arbitrary file as raw bytes.
- Six-stage transformation pipeline.
- BLAKE3-256 output digest.
- Windows x86_64 and Linux x86_64 release packages.
- Terminal progress, retry, cancellation, and output-collision handling.

### Planned for V2 — not part of the stable V1 interface

- One directory as input.
- Recursive traversal of nested directories.
- Aggregation of eligible file bytes into one input stream.
- One output file for the selected directory tree.

Directory processing is not documented as an available V1 command. Do not use experimental or undocumented folder behavior as part of the stable V1 workflow. The V2 rules are recorded separately in [V2 Directory Specification](docs/V2_DIRECTORY_SPECIFICATION.md).

---

## Build from source

Building from source is optional. Most users should use the prebuilt release packages above.

Requirements:

- Git
- Stable Rust toolchain with Cargo
- Rust 2024 edition support

Clone the repository:

```bash
git clone https://github.com/ObsiCrypt/CypherFuckMe.git
cd CypherFuckMe
```

Run validation:

```bash
cargo fmt --all -- --check
cargo test --all-targets --locked
cargo clippy --all-targets --locked -- -D warnings
```

Build the optimized executable:

```bash
cargo build --release --locked
```

Executable locations:

| Operating system | Executable |
|---|---|
| Windows | `target\release\cypherfuckme.exe` |
| Linux | `target/release/cypherfuckme` |

---

## Project documentation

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

---

## License and copyright

CFM is distributed under the [MIT License](LICENSE).

Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)
