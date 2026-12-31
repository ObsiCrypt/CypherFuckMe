// Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)

//! V2 permission preflight and explicit privilege elevation.

use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const RELAUNCH_MARKER: &str = "CFM_ELEVATED_RELAUNCH";

/// Remove the private original-user SID argument inserted by the Windows
/// elevation launcher before normal CLI parsing.
pub fn extract_original_user_sid(args: &mut Vec<OsString>) -> Result<Option<String>, String> {
    let mut found = None;
    let mut index = 0;
    while index < args.len() {
        if args[index] == "--_cfm-original-user-sid" {
            if found.is_some() || index + 1 >= args.len() {
                return Err("Invalid internal original-user SID argument.".to_owned());
            }
            let sid = args
                .remove(index + 1)
                .into_string()
                .map_err(|_| "Invalid internal original-user SID encoding.".to_owned())?;
            args.remove(index);
            if !sid.starts_with("S-1-") {
                return Err("Invalid internal original-user SID.".to_owned());
            }
            found = Some(sid);
        } else {
            index += 1;
        }
    }
    Ok(found)
}

/// Return Some(exit_code) when this process launched an elevated child and
/// should exit; return None when the current process can continue.
pub fn ensure_elevated_if_needed(
    root: &Path,
    output: &Path,
    args: &[OsString],
    before_relaunch: impl FnOnce(),
) -> Result<Option<u8>, String> {
    if std::env::var_os(RELAUNCH_MARKER).is_some() {
        return Ok(None);
    }

    if !permission_preflight(root, output)? || is_elevated() {
        return Ok(None);
    }

    before_relaunch();
    relaunch_elevated(args).map(Some)
}

fn permission_preflight(root: &Path, output: &Path) -> Result<bool, String> {
    let canonical_root = match fs::canonicalize(root) {
        Ok(path) => path,
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => return Ok(true),
        Err(error) => {
            return Err(format!(
                "Could not access input directory '{}': {error}",
                root.display()
            ));
        }
    };
    if !canonical_root.is_dir() {
        return Err(format!(
            "Input path is not a directory: '{}'",
            root.display()
        ));
    }

    let output_parent = output
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    if fs::create_dir_all(output_parent).is_err() {
        return Ok(true);
    }
    if !directory_is_writable(output_parent) {
        return Ok(true);
    }

    let canonical_output_parent = fs::canonicalize(output_parent)
        .ok()
        .filter(|directory| directory != &canonical_root && directory.starts_with(&canonical_root));
    let mut ancestors = Vec::new();
    scan_permissions(
        &canonical_root,
        &canonical_root,
        canonical_output_parent.as_deref(),
        &mut ancestors,
    )
}

fn directory_is_writable(directory: &Path) -> bool {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    let probe = directory.join(format!(
        ".cfm-permission-probe-{}-{unique}",
        std::process::id()
    ));
    match OpenOptions::new().write(true).create_new(true).open(&probe) {
        Ok(file) => {
            drop(file);
            let _ = fs::remove_file(probe);
            true
        }
        Err(_) => false,
    }
}

fn scan_permissions(
    directory: &Path,
    root: &Path,
    output_directory: Option<&Path>,
    ancestors: &mut Vec<PathBuf>,
) -> Result<bool, String> {
    let canonical_directory = match fs::canonicalize(directory) {
        Ok(path) => path,
        Err(_) => return Ok(true),
    };
    if !canonical_directory.starts_with(root) {
        return Ok(false);
    }
    if output_directory
        .is_some_and(|output| output != root && canonical_directory.starts_with(output))
    {
        return Ok(false);
    }
    if ancestors.contains(&canonical_directory) {
        return Ok(false);
    }

    ancestors.push(canonical_directory);
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(_) => {
            ancestors.pop();
            return Ok(true);
        }
    };

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => {
                ancestors.pop();
                return Ok(true);
            }
        };
        let path = entry.path();
        let metadata = match fs::metadata(&path) {
            Ok(metadata) => metadata,
            Err(_)
                if fs::symlink_metadata(&path)
                    .is_ok_and(|metadata| metadata.file_type().is_symlink()) =>
            {
                continue;
            }
            Err(_) => {
                ancestors.pop();
                return Ok(true);
            }
        };
        let canonical = match fs::canonicalize(&path) {
            Ok(path) => path,
            Err(_) => continue,
        };
        if !canonical.starts_with(root) {
            continue;
        }
        if output_directory.is_some_and(|output| output != root && canonical.starts_with(output)) {
            continue;
        }

        if metadata.is_dir() {
            if scan_permissions(&path, root, output_directory, ancestors)? {
                ancestors.pop();
                return Ok(true);
            }
        } else if metadata.is_file() && File::open(&path).is_err() {
            ancestors.pop();
            return Ok(true);
        }
    }

    ancestors.pop();
    Ok(false)
}

fn is_elevated() -> bool {
    #[cfg(unix)]
    {
        Command::new("id")
            .arg("-u")
            .output()
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| String::from_utf8(output.stdout).ok())
            .is_some_and(|uid| uid.trim() == "0")
    }

    #[cfg(windows)]
    {
        Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "[Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent().IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)",
            ])
            .output()
            .ok()
            .filter(|output| output.status.success())
            .and_then(|output| String::from_utf8(output.stdout).ok())
            .is_some_and(|value| value.trim().eq_ignore_ascii_case("true"))
    }
}

fn relaunch_elevated(args: &[OsString]) -> Result<u8, String> {
    #[cfg(unix)]
    {
        let executable = std::env::current_exe()
            .map_err(|error| format!("Could not locate the CFM executable: {error}"))?;
        let status = Command::new("sudo")
            .arg("--")
            .arg("env")
            .arg(format!("{RELAUNCH_MARKER}=1"))
            .arg(executable)
            .args(args)
            .status()
            .map_err(|error| format!("Could not request Root privileges with sudo: {error}"))?;
        Ok(status.code().unwrap_or(1).clamp(0, 255) as u8)
    }

    #[cfg(windows)]
    {
        let executable = std::env::current_exe()
            .map_err(|error| format!("Could not locate the CFM executable: {error}"))?;
        let working_directory = std::env::current_dir()
            .map_err(|error| format!("Could not determine the working directory: {error}"))?;
        let original_user_sid = match std::env::var("CFM_ORIGINAL_USER_SID") {
            Ok(sid) if sid.starts_with("S-1-") => sid,
            _ => current_windows_user_sid()?,
        };
        let mut forwarded_args = args.to_vec();
        forwarded_args.push(OsString::from("--_cfm-original-user-sid"));
        forwarded_args.push(OsString::from(&original_user_sid));
        let argument_line = forwarded_args
            .iter()
            .map(|argument| quote_windows_argument(&argument.to_string_lossy()))
            .collect::<Vec<_>>()
            .join(" ");
        let script = format!(
            "$ErrorActionPreference='Stop'; $env:{RELAUNCH_MARKER}='1'; $env:CFM_ORIGINAL_USER_SID='{}'; try {{ $p=Start-Process -FilePath '{}' -ArgumentList '{}' -WorkingDirectory '{}' -Verb RunAs -Wait -PassThru; exit $p.ExitCode }} catch {{ exit 1223 }}",
            quote_powershell(&original_user_sid),
            quote_powershell(&executable.to_string_lossy()),
            quote_powershell(&argument_line),
            quote_powershell(&working_directory.to_string_lossy())
        );
        let status = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .status()
            .map_err(|error| format!("Could not request Administrator privileges: {error}"))?;
        let code = status.code().unwrap_or(1);
        if code == 1223 {
            return Err("Administrator elevation was declined or cancelled.".to_owned());
        }
        Ok(code.clamp(0, 255) as u8)
    }
}

#[cfg(windows)]
fn current_windows_user_sid() -> Result<String, String> {
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "[Security.Principal.WindowsIdentity]::GetCurrent().User.Value",
        ])
        .output()
        .map_err(|error| format!("Could not determine the original Windows user SID: {error}"))?;
    if !output.status.success() {
        return Err("Could not determine the original Windows user SID.".to_owned());
    }
    let sid = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if !sid.starts_with("S-1-") {
        return Err("Could not determine a valid original Windows user SID.".to_owned());
    }
    Ok(sid)
}

#[cfg(windows)]
fn quote_windows_argument(argument: &str) -> String {
    let mut quoted = String::from("\"");
    let mut backslashes = 0;
    for character in argument.chars() {
        match character {
            '\\' => backslashes += 1,
            '"' => {
                quoted.push_str(&"\\".repeat(backslashes * 2 + 1));
                quoted.push('"');
                backslashes = 0;
            }
            _ => {
                quoted.push_str(&"\\".repeat(backslashes));
                backslashes = 0;
                quoted.push(character);
            }
        }
    }
    quoted.push_str(&"\\".repeat(backslashes * 2));
    quoted.push('"');
    quoted
}

#[cfg(windows)]
fn quote_powershell(value: &str) -> String {
    value.replace('\'', "''")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[cfg(windows)]
    #[test]
    fn current_windows_user_sid_is_resolved_by_powershell() {
        let sid = current_windows_user_sid().expect("resolve current Windows user SID");
        assert!(sid.starts_with("S-1-"));
    }

    #[cfg(windows)]
    #[test]
    fn windows_argument_quoting_preserves_spaces_quotes_and_trailing_backslashes() {
        assert_eq!(
            quote_windows_argument(r"C:\Program Files\CFM\cypherfuckme.exe"),
            r#""C:\Program Files\CFM\cypherfuckme.exe""#
        );
        assert_eq!(
            quote_windows_argument("name\"with-quote"),
            r#""name\"with-quote""#
        );
        assert_eq!(
            quote_windows_argument(r"C:\folder with space\\"),
            "\"C:\\folder with space\\\\\\\\\""
        );
    }

    #[cfg(windows)]
    #[test]
    fn powershell_single_quote_escaping_preserves_apostrophes() {
        assert_eq!(
            quote_powershell(r"C:\Users\O'Brien\CFM"),
            "C:\\Users\\O''Brien\\CFM"
        );
    }

    #[test]
    fn internal_original_user_sid_argument_is_removed_before_cli_parsing() {
        let mut args = vec![
            OsString::from("folder"),
            OsString::from("C:\\input"),
            OsString::from("--_cfm-original-user-sid"),
            OsString::from("S-1-5-21-1000"),
            OsString::from("--output"),
            OsString::from("C:\\result"),
        ];

        let sid = extract_original_user_sid(&mut args).unwrap();
        assert_eq!(sid.as_deref(), Some("S-1-5-21-1000"));
        assert_eq!(
            args,
            vec![
                OsString::from("folder"),
                OsString::from("C:\\input"),
                OsString::from("--output"),
                OsString::from("C:\\result"),
            ]
        );
    }

    #[test]
    fn accessible_tree_and_writable_output_parent_need_no_elevation() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("cfm-preflight-{unique}"));
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("source.bin"), [0x41, 0x42]).unwrap();

        let output = root.join("results").join("tree.cypherfuckme");
        assert!(!permission_preflight(&root, &output).unwrap());

        fs::remove_dir_all(root).unwrap();
    }
}
