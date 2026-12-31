// Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)

//! Command-line parsing and interactive terminal behavior.
//! The accepted CLI contract is documented in docs/CLI_SPECIFICATION.md.

use std::ffi::OsString;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Text { value: String, output: PathBuf },
    File { input: PathBuf, output: PathBuf },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliError(pub String);

impl std::fmt::Display for CliError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for CliError {}

pub fn parse_args<I>(args: I) -> Result<Command, CliError>
where
    I: IntoIterator<Item = OsString>,
{
    let mut args = args.into_iter();
    let mode = args
        .next()
        .ok_or_else(|| CliError(usage().to_owned()))?
        .into_string()
        .map_err(|_| CliError("The command name must be valid UTF-8.".to_owned()))?;

    let value = args
        .next()
        .ok_or_else(|| CliError(usage().to_owned()))?;

    let flag = args
        .next()
        .ok_or_else(|| CliError("Missing required --output argument.".to_owned()))?;
    if flag != OsString::from("--output") {
        return Err(CliError("Expected --output after the input argument.".to_owned()));
    }

    let output = args
        .next()
        .ok_or_else(|| CliError("Missing output path after --output.".to_owned()))?;

    if args.next().is_some() {
        return Err(CliError("Unexpected extra command-line arguments.".to_owned()));
    }

    if output.is_empty() {
        return Err(CliError("Output path cannot be empty.".to_owned()));
    }

    let output = PathBuf::from(output);

    match mode.as_str() {
        "text" => {
            let value = value
                .into_string()
                .map_err(|_| CliError("Text input must be valid UTF-8.".to_owned()))?;
            if value.is_empty() {
                return Err(CliError("Empty input is not allowed.".to_owned()));
            }
            Ok(Command::Text { value, output })
        }
        "file" => {
            if value.is_empty() {
                return Err(CliError("Input file path cannot be empty.".to_owned()));
            }
            Ok(Command::File {
                input: PathBuf::from(value),
                output,
            })
        }
        _ => Err(CliError(usage().to_owned())),
    }
}

fn usage() -> &'static str {
    "Usage:\n  cypherfuckme text <text> --output <path>\n  cypherfuckme file <input-file> --output <path>"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn os(value: &str) -> OsString {
        OsString::from(value)
    }

    #[test]
    fn parses_text_command() {
        let command = parse_args([
            os("text"),
            os("hello"),
            os("--output"),
            os("result.cypherfuckme"),
        ])
        .expect("valid text command");
        assert_eq!(
            command,
            Command::Text {
                value: "hello".to_owned(),
                output: PathBuf::from("result.cypherfuckme"),
            }
        );
    }

    #[test]
    fn parses_file_command() {
        let command = parse_args([
            os("file"),
            os("source.bin"),
            os("--output"),
            os("result"),
        ])
        .expect("valid file command");
        assert_eq!(
            command,
            Command::File {
                input: PathBuf::from("source.bin"),
                output: PathBuf::from("result"),
            }
        );
    }

    #[test]
    fn rejects_missing_output() {
        let result = parse_args([os("text"), os("hello")]);
        assert!(result.is_err());
    }

    #[test]
    fn rejects_empty_text() {
        let result = parse_args([
            os("text"),
            os(""),
            os("--output"),
            os("result"),
        ]);
        assert_eq!(
            result.expect_err("empty text must fail").0,
            "Empty input is not allowed."
        );
    }

    #[test]
    fn rejects_extra_arguments() {
        let result = parse_args([
            os("text"),
            os("hello"),
            os("--output"),
            os("result"),
            os("extra"),
        ]);
        assert!(result.is_err());
    }
}
