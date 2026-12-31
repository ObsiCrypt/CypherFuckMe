// Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)

//! Capability-aware terminal colors with a plain-text fallback.

use std::env;
use std::io::{self, IsTerminal};

#[derive(Clone, Copy)]
pub enum Color {
    Success,
    Error,
    Warning,
    Information,
}

pub fn colorize(message: &str, color: Color, stderr: bool) -> String {
    let stream_is_terminal = if stderr {
        io::stderr().is_terminal()
    } else {
        io::stdout().is_terminal()
    };

    let enabled = stream_is_terminal
        && env::var_os("NO_COLOR").is_none()
        && !env::var("TERM").is_ok_and(|term| term.eq_ignore_ascii_case("dumb"))
        && ansi_supported();
    render(message, color, enabled)
}

fn render(message: &str, color: Color, enabled: bool) -> String {
    if !enabled {
        return message.to_owned();
    }

    let code = match color {
        Color::Success => 32,
        Color::Error => 31,
        Color::Warning => 33,
        Color::Information => 36,
    };
    format!("\x1b[{code}m{message}\x1b[0m")
}

#[cfg(windows)]
fn ansi_supported() -> bool {
    env::var_os("WT_SESSION").is_some()
        || env::var_os("TERM_PROGRAM").is_some()
        || env::var_os("ANSICON").is_some()
        || env::var_os("TERM").is_some()
}

#[cfg(not(windows))]
fn ansi_supported() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_fallback_has_no_escape_sequences() {
        assert_eq!(render("warning", Color::Warning, false), "warning");
    }

    #[test]
    fn supported_terminal_colors_use_semantic_ansi_codes() {
        assert_eq!(render("ok", Color::Success, true), "\x1b[32mok\x1b[0m");
        assert_eq!(render("error", Color::Error, true), "\x1b[31merror\x1b[0m");
        assert_eq!(
            render("warning", Color::Warning, true),
            "\x1b[33mwarning\x1b[0m"
        );
        assert_eq!(
            render("info", Color::Information, true),
            "\x1b[36minfo\x1b[0m"
        );
    }
}

