// Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)

//! Command-line parsing and interactive terminal behavior.

use std::ffi::OsString;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Text {
        value: String,
        output: PathBuf,
    },
    File {
        input: PathBuf,
        output: PathBuf,
    },
    Folder {
        input: PathBuf,
        output: Option<PathBuf>,
    },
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
    let value = args.next().ok_or_else(|| CliError(usage().to_owned()))?;

    match mode.as_str() {
        "text" | "file" => {
            let flag = args
                .next()
                .ok_or_else(|| CliError("Missing required --output argument.".to_owned()))?;
            if flag != OsString::from("--output") {
                return Err(CliError(
                    "Expected --output after the input argument.".to_owned(),
                ));
            }
            let output = args
                .next()
                .ok_or_else(|| CliError("Missing output path after --output.".to_owned()))?;
            if output.is_empty() {
                return Err(CliError("Output path cannot be empty.".to_owned()));
            }
            if args.next().is_some() {
                return Err(CliError(
                    "Unexpected extra command-line arguments.".to_owned(),
                ));
            }
            let output = PathBuf::from(output);
            if mode == "text" {
                let value = value
                    .into_string()
                    .map_err(|_| CliError("Text input must be valid UTF-8.".to_owned()))?;
                if value.is_empty() {
                    return Err(CliError("Empty input is not allowed.".to_owned()));
                }
                Ok(Command::Text { value, output })
            } else {
                if value.is_empty() {
                    return Err(CliError("Input file path cannot be empty.".to_owned()));
                }
                Ok(Command::File {
                    input: PathBuf::from(value),
                    output,
                })
            }
        }
        "folder" => {
            if value.is_empty() {
                return Err(CliError("Input directory path cannot be empty.".to_owned()));
            }
            let next = args.next();
            let output = match next {
                None => None,
                Some(flag) if flag == OsString::from("--output") => {
                    let path = args.next().ok_or_else(|| {
                        CliError("Missing output path after --output.".to_owned())
                    })?;
                    if path.is_empty() {
                        return Err(CliError("Output path cannot be empty.".to_owned()));
                    }
                    Some(PathBuf::from(path))
                }
                Some(_) => {
                    return Err(CliError(
                        "Expected optional --output argument after the input directory.".to_owned(),
                    ));
                }
            };
            if args.next().is_some() {
                return Err(CliError(
                    "Unexpected extra command-line arguments.".to_owned(),
                ));
            }
            Ok(Command::Folder {
                input: PathBuf::from(value),
                output,
            })
        }
        _ => Err(CliError(usage().to_owned())),
    }
}

fn usage() -> &'static str {
    "Usage:\n  cypherfuckme text <text> --output <path>\n  cypherfuckme file <input-file> --output <path>\n  cypherfuckme folder <input-directory> [--output <path>]"
}

#[cfg(test)]
mod tests {
    use super::*;
    fn os(value: &str) -> OsString {
        OsString::from(value)
    }

    #[test]
    fn parses_text_command() {
        assert_eq!(
            parse_args([os("text"), os("hello"), os("--output"), os("result")]).unwrap(),
            Command::Text {
                value: "hello".into(),
                output: "result".into()
            }
        );
    }

    #[test]
    fn parses_file_command() {
        assert_eq!(
            parse_args([os("file"), os("source.bin"), os("--output"), os("result")]).unwrap(),
            Command::File {
                input: "source.bin".into(),
                output: "result".into()
            }
        );
    }

    #[test]
    fn parses_folder_with_optional_output() {
        assert_eq!(
            parse_args([os("folder"), os("source")]).unwrap(),
            Command::Folder {
                input: "source".into(),
                output: None
            }
        );
        assert_eq!(
            parse_args([os("folder"), os("source"), os("--output"), os("out")]).unwrap(),
            Command::Folder {
                input: "source".into(),
                output: Some("out".into())
            }
        );
    }

    #[test]
    fn rejects_missing_output_for_v1() {
        assert!(parse_args([os("text"), os("hello")]).is_err());
    }

    #[test]
    fn rejects_empty_text() {
        assert_eq!(
            parse_args([os("text"), os(""), os("--output"), os("out")])
                .unwrap_err()
                .0,
            "Empty input is not allowed."
        );
    }

    #[test]
    fn rejects_extra_arguments() {
        assert!(
            parse_args([
                os("text"),
                os("hello"),
                os("--output"),
                os("out"),
                os("extra")
            ])
            .is_err()
        );
    }
}
