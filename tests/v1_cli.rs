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
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("100.00%"));
    assert!(stdout.contains(&actual_path.display().to_string()));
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
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Operation skipped."));
    assert!(!stdout.contains('%'));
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

#[test]
fn text_mode_uses_default_filename_when_output_is_a_directory() {
    let directory = fixture_dir("text-default");
    let output = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .args(["text", "hello", "--output"])
        .arg(&directory)
        .output()
        .expect("run CFM");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let digest = fs::read_to_string(directory.join("output.cypherfuckme"))
        .expect("read default text output");
    assert!(is_digest(&digest));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn file_mode_uses_source_filename_when_output_is_a_directory() {
    let directory = fixture_dir("file-default");
    let source = directory.join("source-image.bin");
    let output_directory = directory.join("nested-output");
    fs::create_dir_all(&output_directory).unwrap();
    fs::write(&source, [0x00, 0xFF, 0x41, 0x80]).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .arg("file")
        .arg(&source)
        .arg("--output")
        .arg(&output_directory)
        .output()
        .expect("run CFM");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let digest = fs::read_to_string(output_directory.join("source-image.cypherfuckme"))
        .expect("read default file output");
    assert!(is_digest(&digest));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn text_mode_creates_missing_directory_for_trailing_separator_destination() {
    let directory = fixture_dir("trailing-separator");
    let output_directory = directory.join("new").join("nested");
    let destination = format!(
        "{}{}",
        output_directory.display(),
        std::path::MAIN_SEPARATOR
    );

    let output = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .args(["text", "hello", "--output", &destination])
        .output()
        .expect("run CFM");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(is_digest(
        &fs::read_to_string(output_directory.join("output.cypherfuckme"))
            .expect("read nested default output")
    ));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn zero_byte_file_is_rejected_without_creating_output_or_progress() {
    let directory = fixture_dir("empty-file");
    let source = directory.join("empty.bin");
    let output_path = directory.join("result.cypherfuckme");
    fs::write(&source, []).unwrap();

    let mut child = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .arg("file")
        .arg(&source)
        .arg("--output")
        .arg(directory.join("result"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start CFM");
    child.stdin.take().unwrap().write_all(b"B\n").unwrap();
    let output = child.wait_with_output().expect("wait for CFM");

    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Empty input is not allowed."));
    assert!(!stdout.contains('%'));
    assert!(!output_path.exists());
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn unicode_and_space_paths_work_for_v1_file_mode() {
    let directory = fixture_dir("unicode-path");
    let source_directory = directory.join("répertoire source");
    let output_directory = directory.join("résultats finaux");
    fs::create_dir_all(&source_directory).unwrap();
    fs::create_dir_all(&output_directory).unwrap();
    let source = source_directory.join("image source.bin");
    fs::write(&source, [0x00, 0xFF, 0x41, 0x80]).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .arg("file")
        .arg(&source)
        .arg("--output")
        .arg(&output_directory)
        .output()
        .expect("run CFM");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(is_digest(
        &fs::read_to_string(output_directory.join("image source.cypherfuckme"))
            .expect("read output")
    ));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn collision_custom_name_falls_back_to_fast_rename() {
    let directory = fixture_dir("custom-collision");
    let requested = directory.join("result");
    let existing = directory.join("result.cypherfuckme");
    fs::write(&existing, "preserve-me").unwrap();

    let mut child = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .args(["text", "hello", "--output"])
        .arg(&requested)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start CFM");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"C\n1\nresult\n")
        .unwrap();
    let output = child.wait_with_output().expect("wait for CFM");

    assert!(output.status.success());
    assert_eq!(fs::read_to_string(&existing).unwrap(), "preserve-me");
    assert!(is_digest(
        &fs::read_to_string(directory.join("result (1).cypherfuckme"))
            .expect("read fast-renamed output")
    ));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn collision_choose_another_location_forces_extension_and_creates_parent() {
    let directory = fixture_dir("alternate-location");
    let requested = directory.join("result");
    let existing = directory.join("result.cypherfuckme");
    let alternate = directory.join("new").join("nested").join("chosen.txt");
    fs::write(&existing, "preserve-me").unwrap();

    let mut child = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .args(["text", "hello", "--output"])
        .arg(&requested)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start CFM");
    let input = format!("A\n{}\n", alternate.display());
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().expect("wait for CFM");

    assert!(output.status.success());
    assert_eq!(fs::read_to_string(&existing).unwrap(), "preserve-me");
    assert!(is_digest(
        &fs::read_to_string(
            directory
                .join("new")
                .join("nested")
                .join("chosen.cypherfuckme")
        )
        .expect("read alternate output")
    ));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn relative_output_path_resolves_from_process_working_directory() {
    let directory = fixture_dir("relative-output");
    let output = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .current_dir(&directory)
        .args(["text", "hello", "--output", "nested/result.data"])
        .output()
        .expect("run CFM");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(is_digest(
        &fs::read_to_string(directory.join("nested").join("result.cypherfuckme"))
            .expect("read relative output")
    ));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn collision_custom_name_accepts_a_new_filename() {
    let directory = fixture_dir("custom-name");
    let existing = directory.join("result.cypherfuckme");
    fs::write(&existing, "preserve-me").unwrap();

    let mut child = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .args(["text", "hello", "--output"])
        .arg(directory.join("result"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start CFM");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"C\n1\nrenamed.txt\n")
        .unwrap();
    let output = child.wait_with_output().expect("wait for CFM");

    assert!(output.status.success());
    assert_eq!(fs::read_to_string(&existing).unwrap(), "preserve-me");
    assert!(is_digest(
        &fs::read_to_string(directory.join("renamed.cypherfuckme")).expect("read custom output")
    ));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn collision_fast_rename_uses_first_available_numeric_suffix() {
    let directory = fixture_dir("fast-rename");
    let requested = directory.join("result");
    let existing = directory.join("result.cypherfuckme");
    let first = directory.join("result (1).cypherfuckme");
    fs::write(&existing, "preserve-base").unwrap();
    fs::write(&first, "preserve-first").unwrap();

    let mut child = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .args(["text", "hello", "--output"])
        .arg(&requested)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start CFM");
    child.stdin.take().unwrap().write_all(b"C\n2\n").unwrap();
    let output = child.wait_with_output().expect("wait for CFM");

    assert!(output.status.success());
    assert_eq!(fs::read_to_string(&existing).unwrap(), "preserve-base");
    assert_eq!(fs::read_to_string(&first).unwrap(), "preserve-first");
    assert!(is_digest(
        &fs::read_to_string(directory.join("result (2).cypherfuckme"))
            .expect("read fast-renamed output")
    ));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn missing_input_can_be_retried_after_the_source_becomes_available() {
    use std::io::Read;
    use std::sync::mpsc;
    use std::time::Duration;

    let directory = fixture_dir("retry-input");
    let source = directory.join("appears-after-failure.bin");
    let output_path = directory.join("result.cypherfuckme");

    let mut child = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .arg("file")
        .arg(&source)
        .arg("--output")
        .arg(directory.join("result"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start CFM");

    let mut stdout = child.stdout.take().expect("capture stdout");
    let (sender, receiver) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        let mut byte = [0u8; 1];
        while stdout.read(&mut byte).unwrap_or(0) == 1 {
            if sender.send(byte[0]).is_err() {
                break;
            }
        }
    });

    let mut captured = String::new();
    loop {
        let byte = receiver
            .recv_timeout(Duration::from_secs(5))
            .expect("CFM should reach the retry prompt");
        captured.push(char::from(byte));
        if captured.ends_with("Choose an option: ") {
            break;
        }
    }

    fs::write(&source, [0x41, 0x42, 0x43]).unwrap();
    child.stdin.take().unwrap().write_all(b"A\n").unwrap();
    let status = child.wait().expect("wait for CFM");
    reader.join().expect("stdout reader should finish");
    while let Ok(byte) = receiver.try_recv() {
        captured.push(char::from(byte));
    }

    assert!(status.success(), "CFM output: {captured}");
    assert!(captured.contains("Operation failed."));
    assert!(captured.contains("Operation completed successfully."));
    assert!(captured.contains("0.00%"));
    assert!(captured.contains("100.00%"));
    assert!(is_digest(&fs::read_to_string(output_path).unwrap()));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn help_flag_displays_unified_v2_usage_and_exits_successfully() {
    let output = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .arg("--help")
        .output()
        .expect("run CFM help");

    assert!(output.status.success());
    let help = String::from_utf8_lossy(&output.stdout);
    assert!(help.contains("cypherfuckme text"));
    assert!(help.contains("cypherfuckme file"));
    assert!(help.contains("cypherfuckme folder"));
    assert!(help.contains("[--output <path>]"));
}

#[test]
fn version_flag_displays_the_package_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .arg("--version")
        .output()
        .expect("run CFM version");

    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn second_failed_attempt_stops_without_a_third_retry_prompt() {
    use std::io::Read;
    use std::sync::mpsc;
    use std::time::Duration;

    let directory = fixture_dir("retry-limit");
    let source = directory.join("still-missing.bin");

    let mut child = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .arg("file")
        .arg(&source)
        .arg("--output")
        .arg(directory.join("result"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start CFM");

    let mut stdout = child.stdout.take().expect("capture stdout");
    let (sender, receiver) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        let mut byte = [0u8; 1];
        while stdout.read(&mut byte).unwrap_or(0) == 1 {
            if sender.send(byte[0]).is_err() {
                break;
            }
        }
    });

    let mut captured = String::new();
    loop {
        let byte = receiver
            .recv_timeout(Duration::from_secs(5))
            .expect("CFM should reach the first retry prompt");
        captured.push(char::from(byte));
        if captured.ends_with("Choose an option: ") {
            break;
        }
    }

    child.stdin.take().unwrap().write_all(b"A\n").unwrap();
    let status = child.wait().expect("wait for CFM");
    reader.join().expect("stdout reader should finish");
    while let Ok(byte) = receiver.try_recv() {
        captured.push(char::from(byte));
    }

    assert_eq!(status.code(), Some(1));
    assert_eq!(captured.matches("Choose an option: ").count(), 1);
    assert!(captured.contains("Operation failed."));
    assert!(captured.contains("Could not read input file"));
    assert!(!directory.join("result.cypherfuckme").exists());
    fs::remove_dir_all(directory).unwrap();
}

#[cfg(unix)]
#[test]
fn ctrl_c_cancels_while_waiting_at_retry_prompt_without_retry() {
    use std::io::Read;
    use std::sync::mpsc;
    use std::time::Duration;

    let directory = fixture_dir("ctrl-c-prompt");
    let source = directory.join("missing.bin");

    let mut child = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .arg("file")
        .arg(&source)
        .arg("--output")
        .arg(directory.join("result"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start CFM");

    let _stdin_guard = child
        .stdin
        .take()
        .expect("keep stdin open until cancellation");
    let mut stdout = child.stdout.take().expect("capture stdout");
    let (sender, receiver) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        let mut byte = [0u8; 1];
        while stdout.read(&mut byte).unwrap_or(0) == 1 {
            if sender.send(byte[0]).is_err() {
                break;
            }
        }
    });

    let mut captured = String::new();
    loop {
        let byte = receiver
            .recv_timeout(Duration::from_secs(5))
            .expect("CFM should reach the retry prompt");
        captured.push(char::from(byte));
        if captured.ends_with("Choose an option: ") {
            break;
        }
    }

    let signal = Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .expect("send Ctrl+C signal");
    assert!(signal.success());

    let status = child.wait().expect("wait for cancelled CFM");
    reader.join().expect("stdout reader should finish");
    while let Ok(byte) = receiver.try_recv() {
        captured.push(char::from(byte));
    }

    assert_eq!(status.code(), Some(1));
    assert!(
        captured.contains("Operation cancelled by user."),
        "CFM output: {captured}"
    );
    assert_eq!(captured.matches("Choose an option: ").count(), 1);
    assert!(!directory.join("result.cypherfuckme").exists());
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn large_alternating_file_completes_and_preserves_source() {
    let directory = fixture_dir("large-input");
    let source = directory.join("large-pattern.bin");
    let requested = directory.join("large-output");
    let original = vec![0x55; 64 * 1024];
    fs::write(&source, &original).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .arg("file")
        .arg(&source)
        .arg("--output")
        .arg(&requested)
        .output()
        .expect("run CFM on large input");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(fs::read(&source).unwrap(), original);
    assert!(is_digest(
        &fs::read_to_string(directory.join("large-output.cypherfuckme"))
            .expect("read large output")
    ));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn unicode_text_input_is_processed_as_utf8() {
    let directory = fixture_dir("unicode-text");
    let output = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .args(["text", "مرحبا Café — CFM", "--output"])
        .arg(directory.join("unicode"))
        .output()
        .expect("run CFM with Unicode text");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(is_digest(
        &fs::read_to_string(directory.join("unicode.cypherfuckme"))
            .expect("read Unicode text output")
    ));
    assert!(String::from_utf8_lossy(&output.stdout).contains("100.00%"));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn output_directory_creation_failure_reports_error_and_stops() {
    let directory = fixture_dir("output-dir-failure");
    let blocker = directory.join("not-a-directory");
    fs::write(&blocker, "file").unwrap();
    let requested = blocker.join("nested").join("result");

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

    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Unable to create output directory"));
    assert!(!stdout.contains('%'));
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn collision_created_after_preflight_is_detected_before_overwrite() {
    use std::io::Read;
    use std::sync::mpsc;
    use std::time::Duration;

    let directory = fixture_dir("collision-race");
    let source = directory.join("large-source.bin");
    let requested = directory.join("result");
    let existing = directory.join("result.cypherfuckme");
    fs::write(&source, vec![0x55; 2 * 1024 * 1024]).unwrap();

    let mut child = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .arg("file")
        .arg(&source)
        .arg("--output")
        .arg(&requested)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start CFM");

    let mut stdout = child.stdout.take().expect("capture stdout");
    let (sender, receiver) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        let mut byte = [0u8; 1];
        while stdout.read(&mut byte).unwrap_or(0) == 1 {
            if sender.send(byte[0]).is_err() {
                break;
            }
        }
    });

    let mut captured = String::new();
    loop {
        let byte = receiver
            .recv_timeout(Duration::from_secs(10))
            .expect("CFM should start progress before reading the full file");
        captured.push(char::from(byte));
        if captured.contains("0.00%") {
            break;
        }
    }

    fs::write(&existing, "created-during-processing").unwrap();
    loop {
        let byte = receiver
            .recv_timeout(Duration::from_secs(30))
            .expect("CFM should detect the output collision");
        captured.push(char::from(byte));
        if captured.ends_with("Choose an option: ") {
            break;
        }
    }

    child.stdin.take().unwrap().write_all(b"B\n").unwrap();
    let status = child.wait().expect("wait for CFM");
    reader.join().expect("stdout reader should finish");
    while let Ok(byte) = receiver.try_recv() {
        captured.push(char::from(byte));
    }

    assert!(status.success(), "CFM output: {captured}");
    assert!(captured.contains("Output file already exists."));
    assert!(captured.contains("Operation skipped."));
    assert_eq!(
        fs::read_to_string(&existing).unwrap(),
        "created-during-processing"
    );
    fs::remove_dir_all(directory).unwrap();
}
