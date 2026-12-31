// Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)

use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .args(args)
        .output()
        .expect("CLI process should start")
}

#[test]
fn text_hello_prints_binary_to_terminal() {
    let output = run(&["text", "hello"]);

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "0110100001100101011011000110110001101111\n"
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn text_command_supports_utf8() {
    let output = run(&["text", "é"]);

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "1100001110101001\n"
    );
}

#[test]
fn empty_text_is_rejected() {
    let output = run(&["text", ""]);

    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "Empty input is not allowed.\n"
    );
}

#[test]
fn file_mode_is_not_available_yet() {
    let output = run(&["file", "input.bin"]);

    assert!(!output.status.success());
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("Only the text command is available in this phase."));
}
