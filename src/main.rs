// Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)

mod cli;
mod engine;
mod input;
mod output;
mod progress;
mod random;

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

enum WriteDecision {
    Written(PathBuf),
    Skipped,
}

fn main() -> ExitCode {
    let command = match cli::parse_args(std::env::args_os().skip(1)) {
        Ok(command) => command,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(1);
        }
    };

    let (bytes, requested_output) = match command {
        cli::Command::Text { value, output } => match input::text::prepare_text(&value) {
            Ok(bytes) => (bytes, output),
            Err(error) => {
                eprintln!("{error}");
                return ExitCode::from(1);
            }
        },
        cli::Command::File { input: path, output } => match input::file::read_file(&path) {
            Ok(bytes) => (bytes, output),
            Err(error) => {
                eprintln!("{error}");
                return ExitCode::from(1);
            }
        },
    };

    let mut random = random::ThreadRandom;
    let mut bar = progress::ProgressBar::new();
    if let Err(error) = bar.set(0.0) {
        eprintln!("Unable to render progress: {error}");
        return ExitCode::from(1);
    }

    let digest = match engine::transform_with_progress(&bytes, &mut random, |stage| {
        let percent = (stage as f64 / 6.0) * 99.99;
        let _ = bar.set(percent);
    }) {
        Ok(digest) => digest,
        Err(error) => {
            let _ = bar.clear();
            eprintln!("Operation failed.\n\nError: {error}");
            return ExitCode::from(1);
        }
    };

    match write_with_collision_handling(&requested_output, &digest) {
        Ok(WriteDecision::Written(path)) => {
            if let Err(error) = bar.finish() {
                eprintln!("Unable to finish progress display: {error}");
                return ExitCode::from(1);
            }
            println!("Operation completed successfully.");
            println!("Output: {}", path.display());
            ExitCode::SUCCESS
        }
        Ok(WriteDecision::Skipped) => {
            let _ = bar.clear();
            println!("Operation skipped.");
            ExitCode::SUCCESS
        }
        Err(error) => {
            let _ = bar.clear();
            eprintln!("Operation failed.\n\nError: {error}");
            ExitCode::from(1)
        }
    }
}

fn write_with_collision_handling(
    requested: &Path,
    digest: &str,
) -> Result<WriteDecision, String> {
    let mut destination = output::normalize_path(requested)
        .map_err(|error| format!("Invalid output path: {error}"))?;

    loop {
        match output::write_digest(&destination, digest) {
            Ok(path) => return Ok(WriteDecision::Written(path)),
            Err(output::OutputError::AlreadyExists(existing)) => {
                println!("Output file already exists.\n");
                println!("[A] Choose another location");
                println!("[B] Skip");
                println!("[C] Rename");
                let choice = prompt_choice("Choose an option: ", &['A', 'B', 'C'])?;

                match choice {
                    'A' => {
                        let entered = prompt_line("Enter another output path: ")?;
                        if entered.trim().is_empty() {
                            println!("Invalid choice. Please try again.");
                            continue;
                        }
                        destination = output::normalize_path(Path::new(entered.trim()))
                            .map_err(|error| format!("Invalid output path: {error}"))?;
                    }
                    'B' => return Ok(WriteDecision::Skipped),
                    'C' => {
                        println!("[1] Custom Name");
                        println!("[2] Fast Rename");
                        let rename_choice = prompt_choice("Choose an option: ", &['1', '2'])?;
                        let candidate = if rename_choice == '1' {
                            let name = prompt_line("Enter a filename: ")?;
                            let name = name.trim();
                            if name.is_empty()
                                || Path::new(name).file_name()
                                    != Some(std::ffi::OsStr::new(name))
                            {
                                println!("Invalid filename. Using Fast Rename.");
                                fast_rename(&existing)
                            } else {
                                let custom = existing.parent().unwrap_or(Path::new(".")).join(name);
                                let custom = output::normalize_path(&custom)
                                    .map_err(|error| format!("Invalid filename: {error}"))?;
                                if custom.exists() {
                                    fast_rename(&existing)
                                } else {
                                    custom
                                }
                            }
                        } else {
                            fast_rename(&existing)
                        };
                        destination = candidate;
                    }
                    _ => unreachable!(),
                }
            }
            Err(output::OutputError::Io(error)) => {
                return Err(format!("Unable to create output file: {error}"));
            }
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

fn prompt_line(prompt: &str) -> Result<String, String> {
    print!("{prompt}");
    io::stdout().flush().map_err(|error| error.to_string())?;
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .map_err(|error| format!("Unable to read terminal input: {error}"))?;
    Ok(input)
}

fn prompt_choice(prompt: &str, allowed: &[char]) -> Result<char, String> {
    loop {
        let input = prompt_line(prompt)?;
        let trimmed = input.trim();
        let mut chars = trimmed.chars();
        let Some(choice) = chars.next() else {
            println!("Invalid choice. Please try again.");
            continue;
        };
        if chars.next().is_none() {
            let normalized = choice.to_ascii_uppercase();
            if allowed.contains(&normalized) {
                return Ok(normalized);
            }
        }
        println!("Invalid choice. Please try again.");
    }
}
