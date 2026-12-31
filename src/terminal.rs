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

    if !stream_is_terminal
        || env::var_os("NO_COLOR").is_some()
        || env::var("TERM").is_ok_and(|term| term.eq_ignore_ascii_case("dumb"))
        || !ansi_supported()
    {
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
