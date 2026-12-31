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
    Help,
    Version,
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

    if mode == "--help" || mode == "-h" {
        if args.next().is_some() {
            return Err(CliError(
                "Unexpected extra command-line arguments.".to_owned(),
            ));
        }
        return Ok(Command::Help);
    }
    if mode == "--version" || mode == "-V" {
        if args.next().is_some() {
            return Err(CliError(
                "Unexpected extra command-line arguments.".to_owned(),
            ));
        }
        return Ok(Command::Version);
    }

    let value = args.next().ok_or_else(|| CliError(usage().to_owned()))?;

    match mode.as_str() {
        "text" | "file" => {
            let flag = args
                .next()
                .ok_or_else(|| CliError("Missing required --output argument.".to_owned()))?;
            if flag != "--output" {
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
                Some(flag) if flag == "--output" => {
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

pub fn help_text() -> &'static str {
    "Cypher Fuck Me (CFM) — deliberately lossy data transformation\n\nUsage:\n  cypherfuckme text <text> --output <path>\n  cypherfuckme file <input-file> --output <path>\n  cypherfuckme folder <input-directory> [--output <path>]\n\nOptions:\n  -h, --help       Show this help text\n  -V, --version    Show the application version\n\nThe --output argument is required for text and file modes, and optional for\nfolder mode. It may be a file path or an existing directory. A trailing path\nseparator marks a directory that does not yet exist. Text directory output\ndefaults to output.cypherfuckme; file directory output uses the source filename\nwith its extension replaced. Folder output defaults to the input directory name\nin the current working directory. Folder mode recursively aggregates raw file\nbytes into one result. Existing files are never overwritten.\n\nExit codes: 0 success, 1 failure or cancellation."
}

fn usage() -> &'static str {
    "Usage:\n  cypherfuckme text <text> --output <path>\n  cypherfuckme file <input-file> --output <path>\n  cypherfuckme folder <input-directory> [--output <path>]\nUse --help for details."
}

#[cfg(test)]
mod tests {
    use super::*;
    fn os(value: &str) -> OsString {
        OsString::from(value)
    }

    #[test]
    fn parses_help_and_version_flags() {
        assert_eq!(parse_args([os("--help")]).unwrap(), Command::Help);
        assert_eq!(parse_args([os("-h")]).unwrap(), Command::Help);
        assert_eq!(parse_args([os("--version")]).unwrap(), Command::Version);
        assert_eq!(parse_args([os("-V")]).unwrap(), Command::Version);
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
