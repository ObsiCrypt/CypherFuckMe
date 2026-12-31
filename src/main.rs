// Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)

mod cli;

use std::process::ExitCode;

fn main() -> ExitCode {
    let text = match cli::parse_args(std::env::args_os().skip(1)) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(1);
        }
    };

    let binary = text
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:08b}"))
        .collect::<String>();

    println!("{binary}");
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    #[test]
    fn converts_hello_to_utf8_binary() {
        let binary = "hello"
            .as_bytes()
            .iter()
            .map(|byte| format!("{byte:08b}"))
            .collect::<String>();

        assert_eq!(binary, "0110100001100101011011000110110001101111");
    }

    #[test]
    fn converts_non_ascii_utf8_text() {
        let binary = "é"
            .as_bytes()
            .iter()
            .map(|byte| format!("{byte:08b}"))
            .collect::<String>();

        assert_eq!(binary, "1100001110101001");
    }
}
