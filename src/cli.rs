// Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)

//! Minimal command-line input for the first V1 phase.

use std::ffi::OsString;

#[derive(Debug, PartialEq, Eq)]
pub struct CliError(pub String);

impl std::fmt::Display for CliError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for CliError {}

pub fn parse_args<I>(args: I) -> Result<String, CliError>
where
    I: IntoIterator<Item = OsString>,
{
    let mut args = args.into_iter();

    let mode = args
        .next()
        .ok_or_else(|| CliError("Usage: cypherfuckme text <text>".to_owned()))?;

    if mode != "text" {
        return Err(CliError(
            "Only the text command is available in this phase.".to_owned(),
        ));
    }

    let text = args
        .next()
        .ok_or_else(|| CliError("Missing text input.".to_owned()))?
        .into_string()
        .map_err(|_| CliError("Text input must be valid UTF-8.".to_owned()))?;

    if text.is_empty() {
        return Err(CliError("Empty input is not allowed.".to_owned()));
    }

    if args.next().is_some() {
        return Err(CliError(
            "Unexpected extra command-line arguments.".to_owned(),
        ));
    }

    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn os(value: &str) -> OsString {
        OsString::from(value)
    }

    #[test]
    fn accepts_text_command() {
        assert_eq!(parse_args([os("text"), os("hello")]).unwrap(), "hello");
    }

    #[test]
    fn rejects_empty_text() {
        assert_eq!(
            parse_args([os("text"), os("")]).unwrap_err().0,
            "Empty input is not allowed."
        );
    }

    #[test]
    fn rejects_missing_text() {
        assert!(parse_args([os("text")]).is_err());
    }

    #[test]
    fn rejects_other_modes() {
        assert!(parse_args([os("file"), os("input.bin")]).is_err());
        assert!(parse_args([os("folder"), os("input")]).is_err());
    }

    #[test]
    fn rejects_extra_arguments() {
        assert!(parse_args([os("text"), os("hello"), os("extra")]).is_err());
    }
}
