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
    let path = std::env::temp_dir().join(format!("cfm-v2-{label}-{id}"));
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
fn folder_mode_aggregates_a_nested_tree_and_writes_one_digest() {
    let directory = fixture_dir("nested-output");
    let input = directory.join("project");
    let results = input.join("results");
    fs::create_dir_all(input.join("src").join("nested")).unwrap();
    fs::create_dir_all(&results).unwrap();

    let root_source = input.join("root.bin");
    let nested_source = input.join("src").join("nested").join(".hidden");
    fs::write(&root_source, [0x41, 0x42]).unwrap();
    fs::write(&nested_source, [0x43, 0x44]).unwrap();
    fs::write(input.join("empty.bin"), []).unwrap();
    fs::write(results.join("old-result"), [0xEE, 0xEF]).unwrap();

    let output_path = results.join("project.cypherfuckme");
    let output = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .arg("folder")
        .arg(&input)
        .arg("--output")
        .arg(&output_path)
        .output()
        .expect("run V2 folder mode");

    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let digest = fs::read_to_string(&output_path).expect("read single folder result");
    assert!(is_digest(&digest));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("100.00%"));
    assert!(stdout.contains(&output_path.display().to_string()));
    assert_eq!(fs::read(&root_source).unwrap(), [0x41, 0x42]);
    assert_eq!(fs::read(&nested_source).unwrap(), [0x43, 0x44]);
    assert_eq!(fs::read(results.join("old-result")).unwrap(), [0xEE, 0xEF]);
    assert_eq!(
        fs::read_dir(&results).unwrap().count(),
        2,
        "folder mode must create one result and preserve prior files"
    );

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn folder_mode_uses_input_directory_name_in_current_working_directory_by_default() {
    let directory = fixture_dir("default-output");
    let input = directory.join("my-project");
    fs::create_dir_all(&input).unwrap();
    fs::write(input.join("source.bin"), [0x51, 0x52, 0x53]).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .current_dir(&directory)
        .arg("folder")
        .arg(&input)
        .output()
        .expect("run V2 folder mode with default output");

    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(is_digest(
        &fs::read_to_string(directory.join("my-project.cypherfuckme"))
            .expect("read default folder result")
    ));
    assert!(String::from_utf8_lossy(&output.stdout).contains("100.00%"));

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn folder_mode_forces_extension_and_creates_nested_output_directory() {
    let directory = fixture_dir("explicit-output");
    let input = directory.join("input");
    fs::create_dir_all(&input).unwrap();
    fs::write(input.join("source.bin"), [0x61, 0x62]).unwrap();
    let requested = directory.join("new").join("nested").join("result.data");
    let actual = directory
        .join("new")
        .join("nested")
        .join("result.cypherfuckme");

    let output = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .arg("folder")
        .arg(&input)
        .arg("--output")
        .arg(&requested)
        .output()
        .expect("run V2 folder mode with explicit output");

    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(is_digest(&fs::read_to_string(actual).unwrap()));

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn empty_folder_is_rejected_without_progress_or_output() {
    let directory = fixture_dir("empty-folder");
    let input = directory.join("empty-input");
    fs::create_dir_all(&input).unwrap();
    fs::create_dir_all(input.join("empty-nested-directory")).unwrap();
    fs::write(input.join("empty.bin"), []).unwrap();
    let output_path = directory.join("empty-input.cypherfuckme");

    let output = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .current_dir(&directory)
        .arg("folder")
        .arg(&input)
        .output()
        .expect("run V2 empty folder mode");

    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Empty input is not allowed."));
    assert!(!stdout.contains('%'), "empty input must not start progress");
    assert!(!output_path.exists());

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn folder_collision_skip_preserves_existing_output() {
    let directory = fixture_dir("collision-skip");
    let input = directory.join("input");
    fs::create_dir_all(&input).unwrap();
    fs::write(input.join("source.bin"), [0x71, 0x72]).unwrap();
    let output_path = directory.join("result.cypherfuckme");
    fs::write(&output_path, "preserve-existing").unwrap();

    let mut child = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .arg("folder")
        .arg(&input)
        .arg("--output")
        .arg(directory.join("result"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start V2 folder mode");
    child.stdin.take().unwrap().write_all(b"B\n").unwrap();
    let output = child.wait_with_output().expect("wait for V2 folder mode");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Output file already exists."));
    assert!(stdout.contains("Operation skipped."));
    assert!(
        !stdout.contains('%'),
        "skipped operations must not start progress"
    );
    assert!(!stdout.contains("100.00%"));
    assert_eq!(
        fs::read_to_string(&output_path).unwrap(),
        "preserve-existing"
    );

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn empty_folder_can_be_retried_after_a_source_file_is_added() {
    use std::io::Read;
    use std::sync::mpsc;
    use std::time::Duration;

    let directory = fixture_dir("folder-retry");
    let input = directory.join("input");
    fs::create_dir_all(&input).unwrap();
    fs::write(input.join("empty.bin"), []).unwrap();
    let output_path = directory.join("result.cypherfuckme");

    let mut child = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .arg("folder")
        .arg(&input)
        .arg("--output")
        .arg(directory.join("result"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start V2 folder mode");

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
            .expect("CFM should reach the empty-folder retry prompt");
        captured.push(char::from(byte));
        if captured.ends_with("Choose an option: ") {
            break;
        }
    }

    fs::write(input.join("added-after-failure.bin"), [0x41, 0x42, 0x43]).unwrap();
    child.stdin.take().unwrap().write_all(b"A\n").unwrap();
    let status = child.wait().expect("wait for retried folder operation");
    reader.join().expect("stdout reader should finish");
    while let Ok(byte) = receiver.try_recv() {
        captured.push(char::from(byte));
    }

    assert!(status.success(), "CFM output: {captured}");
    assert!(captured.contains("Empty input is not allowed."));
    assert!(captured.contains("Operation completed successfully."));
    assert!(captured.contains("0.00%"));
    assert!(captured.contains("100.00%"));
    assert!(is_digest(&fs::read_to_string(output_path).unwrap()));

    fs::remove_dir_all(directory).unwrap();
}

#[cfg(unix)]
#[test]
fn folder_mode_requests_sudo_and_restores_original_output_ownership() {
    use std::os::unix::fs::PermissionsExt;

    let sudo_available = Command::new("sudo")
        .args(["-n", "true"])
        .status()
        .is_ok_and(|status| status.success());
    if !sudo_available {
        return;
    }

    let directory = fixture_dir("sudo-ownership");
    let input = directory.join("input");
    let restricted = input.join("restricted");
    fs::create_dir_all(&restricted).unwrap();
    let source = restricted.join("source.bin");
    fs::write(&source, [0x31, 0x32, 0x33]).unwrap();
    fs::set_permissions(&restricted, fs::Permissions::from_mode(0o000)).unwrap();

    let output_path = directory.join("result.cypherfuckme");
    let output = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .arg("folder")
        .arg(&input)
        .arg("--output")
        .arg(directory.join("result"))
        .output()
        .expect("run folder mode with permission-triggered sudo relaunch");

    fs::set_permissions(&restricted, fs::Permissions::from_mode(0o700)).unwrap();
    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(is_digest(&fs::read_to_string(&output_path).unwrap()));

    use std::os::unix::fs::MetadataExt;
    let uid = Command::new("id").arg("-u").output().expect("run id -u");
    let gid = Command::new("id").arg("-g").output().expect("run id -g");
    let expected_uid = String::from_utf8_lossy(&uid.stdout)
        .trim()
        .parse::<u32>()
        .unwrap();
    let expected_gid = String::from_utf8_lossy(&gid.stdout)
        .trim()
        .parse::<u32>()
        .unwrap();
    let metadata = fs::metadata(&output_path).unwrap();
    assert_eq!(metadata.uid(), expected_uid);
    assert_eq!(metadata.gid(), expected_gid);
    assert_eq!(metadata.permissions().mode() & 0o777, 0o644);
    assert_eq!(fs::read(&source).unwrap(), [0x31, 0x32, 0x33]);

    fs::remove_dir_all(directory).unwrap();
}

#[cfg(unix)]
#[test]
fn folder_mode_ctrl_c_cancels_collection_without_creating_output() {
    use std::io::Read;
    use std::sync::mpsc;
    use std::time::Duration;

    let directory = fixture_dir("folder-ctrl-c");
    let input = directory.join("input");
    fs::create_dir_all(&input).unwrap();
    let source = input.join("large.bin");
    let file = fs::File::create(&source).unwrap();
    file.set_len(256 * 1024 * 1024).unwrap();
    let output_path = directory.join("result.cypherfuckme");

    let mut child = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .arg("folder")
        .arg(&input)
        .arg("--output")
        .arg(directory.join("result"))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start V2 folder mode");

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
            .expect("CFM should start folder progress");
        captured.push(char::from(byte));
        if captured.contains("0.00%") {
            break;
        }
    }

    let signal = Command::new("kill")
        .args(["-INT", &child.id().to_string()])
        .status()
        .expect("send Ctrl+C signal");
    assert!(signal.success());

    let status = child.wait().expect("wait for cancelled folder operation");
    reader.join().expect("stdout reader should finish");
    while let Ok(byte) = receiver.try_recv() {
        captured.push(char::from(byte));
    }

    assert_eq!(status.code(), Some(1));
    assert!(
        captured.contains("Operation cancelled by user."),
        "{captured}"
    );
    assert!(!output_path.exists());
    assert_eq!(fs::metadata(source).unwrap().len(), 256 * 1024 * 1024);

    fs::remove_dir_all(directory).unwrap();
}

#[cfg(unix)]
#[test]
fn folder_output_permission_failure_removes_the_partial_result() {
    let identity = Command::new("id").arg("-u").output().expect("run id -u");
    assert!(identity.status.success());
    if String::from_utf8_lossy(&identity.stdout).trim() == "0" {
        return;
    }

    let directory = fixture_dir("folder-output-cleanup");
    let input = directory.join("input");
    fs::create_dir_all(&input).unwrap();
    let source = input.join("source.bin");
    fs::write(&source, [0x21, 0x22, 0x23]).unwrap();
    let output_path = directory.join("result.cypherfuckme");

    let output = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .arg("folder")
        .arg(&input)
        .arg("--output")
        .arg(directory.join("result"))
        .env("SUDO_UID", "4294967294")
        .env("SUDO_GID", "4294967294")
        .output()
        .expect("run V2 folder mode with a deliberately invalid owner");

    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Could not restore output ownership"));
    assert!(
        !output_path.exists(),
        "failed permission application must remove the result"
    );
    assert_eq!(fs::read(&source).unwrap(), [0x21, 0x22, 0x23]);

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn folder_collision_choose_another_location_uses_the_selected_output_path() {
    let directory = fixture_dir("folder-collision-alternate");
    let input = directory.join("input");
    fs::create_dir_all(&input).unwrap();
    fs::write(input.join("source.bin"), [0x41, 0x42]).unwrap();

    let existing = directory.join("existing.cypherfuckme");
    fs::write(&existing, "preserve-existing").unwrap();
    let alternate = directory
        .join("alternate")
        .join("nested")
        .join("final.data");
    let actual = directory
        .join("alternate")
        .join("nested")
        .join("final.cypherfuckme");

    let mut child = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .arg("folder")
        .arg(&input)
        .arg("--output")
        .arg(directory.join("existing"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start V2 folder mode");
    let input_lines = format!("A\n{}\n", alternate.display());
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input_lines.as_bytes())
        .unwrap();
    let output = child.wait_with_output().expect("wait for alternate output");

    assert!(
        output.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(is_digest(&fs::read_to_string(actual).unwrap()));
    assert_eq!(fs::read_to_string(existing).unwrap(), "preserve-existing");
    assert!(String::from_utf8_lossy(&output.stdout).contains("100.00%"));

    fs::remove_dir_all(directory).unwrap();
}

#[cfg(windows)]
#[test]
fn folder_output_acl_uses_the_original_sid_forwarded_to_the_elevated_child() {
    let directory = fixture_dir("windows-original-sid");
    let input = directory.join("input");
    fs::create_dir_all(&input).unwrap();
    fs::write(input.join("source.bin"), [0x31, 0x32, 0x33]).unwrap();
    let output_path = directory.join("result.cypherfuckme");

    let identity = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "[Security.Principal.WindowsIdentity]::GetCurrent().User.Value",
        ])
        .output()
        .expect("resolve current Windows SID");
    assert!(identity.status.success());
    let sid = String::from_utf8_lossy(&identity.stdout).trim().to_owned();
    assert!(sid.starts_with("S-1-"));

    let output = Command::new(env!("CARGO_BIN_EXE_cypherfuckme"))
        .arg("folder")
        .arg(&input)
        .arg("--output")
        .arg(directory.join("result"))
        .arg("--_cfm-original-user-sid")
        .arg(&sid)
        .env("CFM_ELEVATED_RELAUNCH", "1")
        .output()
        .expect("run V2 as the elevated child with the original SID");

    assert!(
        output.status.success(),
        "stdout: {}\\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(is_digest(&fs::read_to_string(&output_path).unwrap()));

    let acl = Command::new("icacls")
        .arg(&output_path)
        .output()
        .expect("inspect output ACL");
    assert!(acl.status.success());
    let acl_text = String::from_utf8_lossy(&acl.stdout);
    let account = Command::new("whoami")
        .output()
        .expect("resolve original Windows account");
    assert!(account.status.success());
    let account = String::from_utf8_lossy(&account.stdout).trim().to_owned();
    assert!(acl_text.contains(&account), "{acl_text}");
    assert!(acl_text.contains("(R,W,D)"), "{acl_text}");
    assert!(
        acl_text.contains("Everyone:(R)") || acl_text.contains("*S-1-1-0:(R)"),
        "{acl_text}"
    );

    fs::remove_dir_all(directory).unwrap();
}
