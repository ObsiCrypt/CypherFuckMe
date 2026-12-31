// Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)

use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

fn fixture_dir(label: &str) -> std::path::PathBuf {
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("cfm-integration-{label}-{id}"));
    fs::create_dir_all(&path).unwrap();
    path
}

fn is_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

#[test]
fn text_mode_writes_one_digest_to_the_requested_extension() {
    let directory = fixture_dir("text");
    let requested = directory.join("result.txt");
    let output = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .args(["text", "hello", "--output"])
        .arg(&requested)
        .output()
        .expect("run CFM");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let actual_path = directory.join("result.cypherfuckme");
    let digest = fs::read_to_string(&actual_path).expect("read output digest");
    assert!(is_digest(&digest));
    assert!(String::from_utf8_lossy(&output.stdout).contains(&actual_path.display().to_string()));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn file_mode_preserves_source_and_writes_a_digest() {
    let directory = fixture_dir("file");
    let source = directory.join("source.bin");
    let requested = directory.join("output");
    let original = [0x00, 0xFF, 0x41, 0x80];
    fs::write(&source, original).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .arg("file")
        .arg(&source)
        .arg("--output")
        .arg(&requested)
        .output()
        .expect("run CFM");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(fs::read(&source).unwrap(), original);
    let digest = fs::read_to_string(directory.join("output.cypherfuckme")).unwrap();
    assert!(is_digest(&digest));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn collision_skip_does_not_replace_existing_output() {
    let directory = fixture_dir("collision");
    let requested = directory.join("result");
    let output_path = directory.join("result.cypherfuckme");
    fs::write(&output_path, "existing").unwrap();

    let mut child = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .args(["text", "hello", "--output"])
        .arg(&requested)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start CFM");
    child.stdin.take().unwrap().write_all(b"B\n").unwrap();
    let output = child.wait_with_output().expect("wait for CFM");

    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("Operation skipped."));
    assert_eq!(fs::read_to_string(&output_path).unwrap(), "existing");
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn empty_text_is_rejected_without_creating_output() {
    let directory = fixture_dir("empty");
    let requested = directory.join("result");
    let output = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .args(["text", "", "--output"])
        .arg(&requested)
        .output()
        .expect("run CFM");

    assert_eq!(output.status.code(), Some(1));
    assert!(!directory.join("result.cypherfuckme").exists());
    fs::remove_dir_all(directory).unwrap();
}
