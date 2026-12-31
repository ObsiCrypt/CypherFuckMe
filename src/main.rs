// Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)

mod cli;
mod engine;
mod input;
mod output;
mod progress;
mod random;

use std::process::ExitCode;

fn main() -> ExitCode {
    let command = match cli::parse_args(std::env::args_os().skip(1)) {
        Ok(command) => command,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(1);
        }
    };

    let (bytes, output_path) = match command {
        cli::Command::Text { value, output } => {
            match input::text::prepare_text(&value) {
                Ok(bytes) => (bytes, output),
                Err(error) => {
                    eprintln!("{error}");
                    return ExitCode::from(1);
                }
            }
        }
        cli::Command::File { input: path, output } => {
            match input::file::read_file(&path) {
                Ok(bytes) => (bytes, output),
                Err(error) => {
                    eprintln!("{error}");
                    return ExitCode::from(1);
                }
            }
        }
    };

    let mut random = random::ThreadRandom;
    match engine::transform(&bytes, &mut random) {
        Ok(digest) => {
            eprintln!(
                "Input accepted ({} bytes). Digest generated, but output handling is not implemented yet: {}",
                bytes.len(),
                output_path.display()
            );
            let _ = digest;
            ExitCode::from(1)
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(1)
        }
    }
}
