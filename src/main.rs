// Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)

mod cli;
mod engine;
mod input;
mod output;
mod privilege;
mod progress;
mod random;
mod terminal;

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

static CANCELLED: AtomicBool = AtomicBool::new(false);
const MAX_ATTEMPTS: usize = 2;

enum DestinationDecision {
    Ready(PathBuf),
    Skipped,
}

enum PreparedInput {
    Text(String),
    File(input::file::PreparedFile),
    Folder { root: PathBuf, output: PathBuf },
}

impl PreparedInput {
    fn read_all<C: FnMut() -> bool>(self, mut is_cancelled: C) -> Result<Vec<u8>, String> {
        if is_cancelled() {
            return Err("Operation cancelled by user.".to_owned());
        }
        match self {
            Self::Text(value) => input::text::prepare_text(&value),
            Self::File(file) => file.read_all_with_cancel(is_cancelled),
            Self::Folder { root, output } => {
                input::directory::read_directory_with_cancel(&root, &output, is_cancelled)
            }
        }
    }
}

fn main() -> ExitCode {
    if let Err(error) = ctrlc::set_handler(|| {
        CANCELLED.store(true, Ordering::SeqCst);
    }) {
        eprintln!(
            "{}",
            terminal::colorize(
                &format!("Unable to initialize Ctrl+C handling: {error}"),
                terminal::Color::Error,
                true
            )
        );
        return ExitCode::from(1);
    }

    let mut original_args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let original_user_sid = match privilege::extract_original_user_sid(&mut original_args) {
        Ok(sid) => sid,
        Err(error) => {
            eprintln!(
                "{}",
                terminal::colorize(&error, terminal::Color::Error, true)
            );
            return ExitCode::from(1);
        }
    };
    let command = match cli::parse_args(original_args.clone()) {
        Ok(command) => command,
        Err(error) => {
            eprintln!(
                "{}",
                terminal::colorize(&error.to_string(), terminal::Color::Error, true)
            );
            return ExitCode::from(1);
        }
    };

    match &command {
        cli::Command::Help => {
            println!("{}", cli::help_text());
            return ExitCode::SUCCESS;
        }
        cli::Command::Version => {
            println!("cypherfuckme {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        _ => {}
    }

    for attempt in 1..=MAX_ATTEMPTS {
        if is_cancelled() {
            return cancelled_exit();
        }

        let (mut prepared_input, requested_output) = match prepare_command(&command) {
            Ok(prepared) => prepared,
            Err(error) => {
                if is_cancelled() || error == "Operation cancelled by user." {
                    return cancelled_exit();
                }
                if !retry_or_exit(&error, attempt) {
                    return ExitCode::from(1);
                }
                continue;
            }
        };

        let is_folder = matches!(&prepared_input, PreparedInput::Folder { .. });
        let destination = match resolve_destination(&requested_output, !is_folder) {
            Ok(DestinationDecision::Ready(path)) => path,
            Ok(DestinationDecision::Skipped) => {
                println!(
                    "{}",
                    terminal::colorize("Operation skipped.", terminal::Color::Information, false)
                );
                return ExitCode::SUCCESS;
            }
            Err(error) => {
                if is_cancelled() || error == "Operation cancelled by user." {
                    return cancelled_exit();
                }
                if !retry_or_exit(&error, attempt) {
                    return ExitCode::from(1);
                }
                continue;
            }
        };

        if let PreparedInput::Folder { root, output } = &mut prepared_input {
            if let Err(error) = input::directory::validate_nonempty_directory(root, &destination) {
                let message = format!("Invalid folder input: {error}");
                if !retry_or_exit(&message, attempt) {
                    return ExitCode::from(1);
                }
                continue;
            }
            *output = destination.clone();
        }

        if is_cancelled() {
            return cancelled_exit();
        }

        let mut bar = progress::ProgressBar::new();
        if let Err(error) = bar.set(0.0) {
            let message = format!("Unable to render progress: {error}");
            if !retry_or_exit(&message, attempt) {
                return ExitCode::from(1);
            }
            continue;
        }

        if let PreparedInput::Folder { root, output } = &prepared_input {
            match privilege::ensure_elevated_if_needed(root, output, &original_args, || {
                let _ = bar.clear();
            }) {
                Ok(Some(exit_code)) => {
                    let _ = bar.clear();
                    return ExitCode::from(exit_code);
                }
                Ok(None) => {}
                Err(error) => {
                    let _ = bar.clear();
                    eprintln!(
                        "{}",
                        terminal::colorize(&error, terminal::Color::Error, true)
                    );
                    return ExitCode::from(1);
                }
            }
        }

        let restore_original_owner = matches!(&prepared_input, PreparedInput::Folder { .. });
        let bytes = match prepared_input.read_all(is_cancelled) {
            Ok(bytes) => bytes,
            Err(error) => {
                let _ = bar.clear();
                if is_cancelled() || error == "Operation cancelled by user." {
                    return cancelled_exit();
                }
                if !retry_or_exit(&error, attempt) {
                    return ExitCode::from(1);
                }
                continue;
            }
        };

        if bytes.is_empty() {
            let _ = bar.clear();
            if !retry_or_exit("Empty input is not allowed.", attempt) {
                return ExitCode::from(1);
            }
            continue;
        }

        let mut random = random::ThreadRandom;
        let mut progress_error = None;
        let digest = match engine::transform_with_progress_and_cancel(
            &bytes,
            &mut random,
            |stage| {
                let percent = (stage as f64 / 6.0) * 99.99;
                if let Err(error) = bar.set(percent) {
                    progress_error = Some(format!("Unable to update progress: {error}"));
                }
            },
            is_cancelled,
        ) {
            Ok(digest) => digest,
            Err(error) => {
                let _ = bar.clear();
                if is_cancelled() || error == "Operation cancelled by user." {
                    return cancelled_exit();
                }
                if !retry_or_exit(&error, attempt) {
                    return ExitCode::from(1);
                }
                continue;
            }
        };

        if let Some(error) = progress_error {
            let _ = bar.clear();
            if !retry_or_exit(&error, attempt) {
                return ExitCode::from(1);
            }
            continue;
        }

        if is_cancelled() {
            let _ = bar.clear();
            return cancelled_exit();
        }

        match write_digest_with_collision(
            &destination,
            &digest,
            &mut bar,
            restore_original_owner,
            original_user_sid.as_deref(),
        ) {
            Ok(Some(path)) => {
                if let Err(error) = bar.finish() {
                    eprintln!(
                        "{}",
                        terminal::colorize(
                            &format!(
                                "Operation failed.\n\nError: Unable to finish progress display: {error}"
                            ),
                            terminal::Color::Error,
                            true
                        )
                    );
                    return ExitCode::from(1);
                }
                println!(
                    "{}",
                    terminal::colorize(
                        "Operation completed successfully.",
                        terminal::Color::Success,
                        false
                    )
                );
                println!(
                    "{}",
                    terminal::colorize(
                        &format!("Output: {}", path.display()),
                        terminal::Color::Information,
                        false
                    )
                );
                return ExitCode::SUCCESS;
            }
            Ok(None) => {
                println!(
                    "{}",
                    terminal::colorize("Operation skipped.", terminal::Color::Information, false)
                );
                return ExitCode::SUCCESS;
            }
            Err(message) => {
                let _ = bar.clear();
                if is_cancelled() || message == "Operation cancelled by user." {
                    return cancelled_exit();
                }
                if !retry_or_exit(&message, attempt) {
                    return ExitCode::from(1);
                }
            }
        }
    }

    ExitCode::from(1)
}

fn write_digest_with_collision(
    initial_destination: &Path,
    digest: &str,
    bar: &mut progress::ProgressBar,
    restore_original_owner: bool,
    original_user_sid: Option<&str>,
) -> Result<Option<PathBuf>, String> {
    let mut destination = initial_destination.to_path_buf();
    loop {
        let write_result = if restore_original_owner {
            output::write_digest_for_original_user(&destination, digest, original_user_sid)
        } else {
            output::write_digest(&destination, digest)
        };
        match write_result {
            Ok(path) => return Ok(Some(path)),
            Err(output::OutputError::AlreadyExists(_)) => {
                bar.clear()
                    .map_err(|error| format!("Unable to update progress: {error}"))?;
                match resolve_destination(&destination, !restore_original_owner)? {
                    DestinationDecision::Ready(next) => {
                        destination = next;
                        *bar = progress::ProgressBar::new();
                        bar.set(99.99)
                            .map_err(|error| format!("Unable to update progress: {error}"))?;
                    }
                    DestinationDecision::Skipped => return Ok(None),
                }
            }
            Err(output::OutputError::Io(error)) => {
                return Err(format!("Unable to create output file: {error}"));
            }
        }
    }
}

fn prepare_command(command: &cli::Command) -> Result<(PreparedInput, PathBuf), String> {
    match command {
        cli::Command::Text { value, output } => {
            input::text::validate_text(value)?;
            let destination = resolve_v1_output(output, Path::new("output.cypherfuckme"));
            Ok((PreparedInput::Text(value.clone()), destination))
        }
        cli::Command::File {
            input: path,
            output,
        } => {
            let prepared = input::file::prepare_file(path)?;
            let filename = path.file_name().ok_or_else(|| {
                "Could not determine input filename for default output.".to_owned()
            })?;
            let mut default_name = PathBuf::from(filename);
            default_name.set_extension(output::OUTPUT_EXTENSION);
            let destination = resolve_v1_output(output, &default_name);
            Ok((PreparedInput::File(prepared), destination))
        }
        cli::Command::Help | cli::Command::Version => {
            unreachable!("help and version return before processing")
        }
        cli::Command::Folder {
            input: path,
            output,
        } => {
            let default_output = if let Some(output) = output {
                output.clone()
            } else {
                let name = path.file_name().ok_or_else(|| {
                    "Could not determine input directory name for default output.".to_owned()
                })?;
                std::env::current_dir()
                    .map_err(|error| format!("Could not determine current directory: {error}"))?
                    .join(name)
            };
            let normalized_output = output::normalize_path(&default_output)
                .map_err(|error| format!("Invalid output path: {error}"))?;
            input::directory::validate_directory_root(path)?;
            Ok((
                PreparedInput::Folder {
                    root: path.clone(),
                    output: normalized_output.clone(),
                },
                normalized_output,
            ))
        }
    }
}

fn resolve_v1_output(requested: &Path, default_filename: &Path) -> PathBuf {
    let is_directory = requested.is_dir() || {
        let raw = requested.as_os_str().to_string_lossy();
        #[cfg(windows)]
        {
            raw.ends_with('/') || raw.ends_with('\\')
        }
        #[cfg(not(windows))]
        {
            raw.ends_with('/')
        }
    };

    if is_directory {
        requested.join(default_filename)
    } else {
        requested.to_path_buf()
    }
}

fn resolve_destination(
    requested: &Path,
    create_parent: bool,
) -> Result<DestinationDecision, String> {
    let mut destination = output::normalize_path(requested)
        .map_err(|error| format!("Invalid output path: {error}"))?;

    if create_parent && let Some(parent) = destination.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("Unable to create output directory: {error}"))?;
    }

    loop {
        if !destination.exists() {
            return Ok(DestinationDecision::Ready(destination));
        }

        println!(
            "{}",
            terminal::colorize(
                "Output file already exists.\n",
                terminal::Color::Warning,
                false
            )
        );
        println!(
            "{}",
            terminal::colorize(
                "[A] Choose another location",
                terminal::Color::Information,
                false
            )
        );
        println!(
            "{}",
            terminal::colorize("[B] Skip", terminal::Color::Information, false)
        );
        println!(
            "{}",
            terminal::colorize("[C] Rename", terminal::Color::Information, false)
        );
        let choice = prompt_choice("Choose an option: ", &['A', 'B', 'C'])?;

        match choice {
            'A' => {
                let entered = prompt_line("Enter another output path: ")?;
                if entered.trim().is_empty() {
                    println!(
                        "{}",
                        terminal::colorize(
                            "Invalid choice. Please try again.",
                            terminal::Color::Warning,
                            false
                        )
                    );
                    continue;
                }
                destination = output::normalize_path(Path::new(entered.trim()))
                    .map_err(|error| format!("Invalid output path: {error}"))?;
                if let Some(parent) = destination.parent() {
                    std::fs::create_dir_all(parent)
                        .map_err(|error| format!("Unable to create output directory: {error}"))?;
                }
            }
            'B' => return Ok(DestinationDecision::Skipped),
            'C' => {
                println!(
                    "{}",
                    terminal::colorize("[1] Custom Name", terminal::Color::Information, false)
                );
                println!(
                    "{}",
                    terminal::colorize("[2] Fast Rename", terminal::Color::Information, false)
                );
                let rename_choice = prompt_choice("Choose an option: ", &['1', '2'])?;
                destination = if rename_choice == '1' {
                    let name = prompt_line("Enter a filename: ")?;
                    let name = name.trim();
                    if name.is_empty()
                        || Path::new(name).file_name() != Some(std::ffi::OsStr::new(name))
                    {
                        println!(
                            "{}",
                            terminal::colorize(
                                "Invalid filename. Using Fast Rename.",
                                terminal::Color::Warning,
                                false
                            )
                        );
                        fast_rename(&destination)
                    } else {
                        let custom = destination.parent().unwrap_or(Path::new(".")).join(name);
                        let custom = output::normalize_path(&custom)
                            .map_err(|error| format!("Invalid filename: {error}"))?;
                        if custom.exists() {
                            fast_rename(&destination)
                        } else {
                            custom
                        }
                    }
                } else {
                    fast_rename(&destination)
                };
            }
            _ => unreachable!(),
        }
    }
}

fn fast_rename(existing: &Path) -> PathBuf {
    let parent = existing.parent().unwrap_or(Path::new("."));
    let stem = existing
        .file_stem()
        .unwrap_or_else(|| std::ffi::OsStr::new("output"))
        .to_string_lossy();

    for suffix in 1u64.. {
        let candidate = parent.join(format!("{stem} ({suffix}).cypherfuckme"));
        if !candidate.exists() {
            return candidate;
        }
    }

    unreachable!("u64 suffix space exhausted")
}

fn retry_or_exit(error: &str, attempt: usize) -> bool {
    if attempt >= MAX_ATTEMPTS {
        println!(
            "{}",
            terminal::colorize(
                &format!("Operation failed.\n\nError: {error}"),
                terminal::Color::Error,
                false
            )
        );
        return false;
    }

    println!(
        "{}",
        terminal::colorize("Operation failed.\n", terminal::Color::Error, false)
    );
    println!(
        "{}",
        terminal::colorize(&format!("Error: {error}\n"), terminal::Color::Error, false)
    );
    println!(
        "{}",
        terminal::colorize("[A] Retry", terminal::Color::Information, false)
    );
    println!(
        "{}",
        terminal::colorize("[B] Exit", terminal::Color::Information, false)
    );

    match prompt_choice("Choose an option: ", &['A', 'B']) {
        Ok('A') => true,
        Ok('B') => false,
        Ok(_) => false,
        Err(error) if is_cancelled() || error == "Operation cancelled by user." => {
            println!(
                "{}",
                terminal::colorize(
                    "Operation cancelled by user.",
                    terminal::Color::Warning,
                    false
                )
            );
            false
        }
        Err(error) => {
            println!(
                "{}",
                terminal::colorize(&error, terminal::Color::Error, false)
            );
            false
        }
    }
}

fn prompt_line(prompt: &str) -> Result<String, String> {
    if is_cancelled() {
        return Err("Operation cancelled by user.".to_owned());
    }

    print!(
        "{}",
        terminal::colorize(prompt, terminal::Color::Information, false)
    );
    io::stdout().flush().map_err(|error| error.to_string())?;

    // Read on a worker so the main thread can observe Ctrl+C even when stdin
    // is waiting for a line on Windows or Unix.
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let mut input = String::new();
        let result = match io::stdin().read_line(&mut input) {
            Ok(0) if is_cancelled() => Err("Operation cancelled by user.".to_owned()),
            Ok(0) => Err("Input stream closed.".to_owned()),
            Ok(_) => Ok(input),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {
                Err("Operation cancelled by user.".to_owned())
            }
            Err(error) => Err(format!("Unable to read terminal input: {error}")),
        };
        let _ = sender.send(result);
    });

    loop {
        if is_cancelled() {
            return Err("Operation cancelled by user.".to_owned());
        }
        match receiver.recv_timeout(Duration::from_millis(50)) {
            Ok(Err(_)) if is_cancelled() => {
                return Err("Operation cancelled by user.".to_owned());
            }
            Ok(result) => return result,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                return Err("Unable to read terminal input.".to_owned());
            }
        }
    }
}

fn prompt_choice(prompt: &str, allowed: &[char]) -> Result<char, String> {
    loop {
        let input = prompt_line(prompt)?;
        let trimmed = input.trim();
        let mut chars = trimmed.chars();
        let Some(choice) = chars.next() else {
            println!(
                "{}",
                terminal::colorize(
                    "Invalid choice. Please try again.",
                    terminal::Color::Warning,
                    false
                )
            );
            continue;
        };
        if chars.next().is_none() {
            let normalized = choice.to_ascii_uppercase();
            if allowed.contains(&normalized) {
                return Ok(normalized);
            }
        }
        println!(
            "{}",
            terminal::colorize(
                "Invalid choice. Please try again.",
                terminal::Color::Warning,
                false
            )
        );
    }
}

fn is_cancelled() -> bool {
    CANCELLED.load(Ordering::SeqCst)
}

fn cancelled_exit() -> ExitCode {
    println!(
        "{}",
        terminal::colorize(
            "Operation cancelled by user.",
            terminal::Color::Warning,
            false
        )
    );
    ExitCode::from(1)
}
