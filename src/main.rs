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

    let prepared = match command {
        cli::Command::Text { value, output: _ } => input::text::prepare_text(&value),
        cli::Command::File { input: path, output: _ } => input::file::read_file(&path),
    };

    match prepared {
        Ok(bytes) => {
            eprintln!(
                "Input accepted ({} bytes). Transformation and output stages are not implemented yet.",
                bytes.len()
            );
            ExitCode::from(1)
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(1)
        }
    }
}
