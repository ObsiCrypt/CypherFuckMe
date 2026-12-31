// Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)

//! Terminal progress reporting shared by V1 and V2.
//! Normative behavior: docs/CLI_SPECIFICATION.md.

use std::io::{self, Write};

const BAR_WIDTH: usize = 20;
pub struct ProgressBar {
    unicode: bool,
    finished: bool,
}

impl ProgressBar {
    pub fn new() -> Self {
        Self {
            unicode: unicode_supported(),
            finished: false,
        }
    }

    /// Render an instantaneous update in the existing terminal line.
    pub fn set(&mut self, percent: f64) -> io::Result<()> {
        print!("{}", render_line(percent, self.unicode));
        io::stdout().flush()
    }

    /// Mark the operation complete and leave the 100% bar on screen.
    pub fn finish(&mut self) -> io::Result<()> {
        self.set(100.0)?;
        println!();
        self.finished = true;
        Ok(())
    }

    /// End an incomplete line before an error or interactive prompt.
    pub fn clear(&mut self) -> io::Result<()> {
        if !self.finished {
            println!();
            io::stdout().flush()?;
            self.finished = true;
        }
        Ok(())
    }
}

impl Default for ProgressBar {
    fn default() -> Self {
        Self::new()
    }
}

fn render_line(percent: f64, unicode: bool) -> String {
    let percent = percent.clamp(0.0, 100.0);
    let filled = ((percent / 100.0) * BAR_WIDTH as f64).floor() as usize;
    let empty = BAR_WIDTH - filled;
    let (full, blank) = if unicode { ('█', '░') } else { ('#', '-') };

    format!(
        "\r[{}{}] {:>6.2}%",
        full.to_string().repeat(filled),
        blank.to_string().repeat(empty),
        percent
    )
}

fn unicode_supported() -> bool {
    if std::env::var_os("WT_SESSION").is_some() || std::env::var_os("TERM_PROGRAM").is_some() {
        return true;
    }

    match std::env::var("TERM") {
        Ok(term) => !term.eq_ignore_ascii_case("dumb"),
        Err(_) => cfg!(unix),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_bar_can_render_and_finish() {
        let mut bar = ProgressBar::new();
        bar.set(0.0).expect("zero progress should render");
        bar.set(50.0).expect("midpoint should render");
        bar.finish().expect("completion should render");
    }

    #[test]
    fn progress_values_are_clamped() {
        let mut bar = ProgressBar::new();
        bar.set(-10.0).expect("negative values should be clamped");
        bar.set(150.0).expect("values above 100 should be clamped");
        bar.clear().expect("bar should clear");
    }

    #[test]
    fn progress_line_has_fixed_width_and_two_decimal_places() {
        let line = render_line(50.0, true);
        let bar = line
            .trim_start_matches('\\r')
            .split(']')
            .next()
            .expect("bar segment")
            .trim_start_matches('[');
        assert_eq!(bar.chars().count(), BAR_WIDTH);
        assert!(line.ends_with("50.00%"));
    }

    #[test]
    fn ascii_progress_fallback_uses_hash_and_dash() {
        let line = render_line(25.0, false);
        assert!(line.contains("#####"));
        assert!(line.contains("---------------"));
        assert!(line.ends_with("25.00%"));
    }
}
