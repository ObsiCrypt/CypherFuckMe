// Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)

//! Output path normalization, collision-safe creation, and digest writing.
//! Normative behavior: docs/INPUT_OUTPUT_SPECIFICATION.md.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub const OUTPUT_EXTENSION: &str = "cypherfuckme";

#[derive(Debug)]
pub enum OutputError {
    Io(io::Error),
    AlreadyExists(PathBuf),
}

impl std::fmt::Display for OutputError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "{error}"),
            Self::AlreadyExists(path) => {
                write!(formatter, "Output file already exists: {}", path.display())
            }
        }
    }
}

impl std::error::Error for OutputError {}

impl From<io::Error> for OutputError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Resolve a requested output path against the process working directory and
/// force the .cypherfuckme extension.
pub fn normalize_path(requested: &Path) -> io::Result<PathBuf> {
    if requested.as_os_str().is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Output path cannot be empty.",
        ));
    }

    let absolute = if requested.is_absolute() {
        requested.to_path_buf()
    } else {
        std::env::current_dir()?.join(requested)
    };

    let mut normalized = absolute;
    normalized.set_extension(OUTPUT_EXTENSION);
    Ok(normalized)
}

/// Create missing parent directories, then atomically create the output file
/// without ever replacing an existing file.
pub fn write_digest(requested: &Path, digest: &str) -> Result<PathBuf, OutputError> {
    write_digest_internal(requested, digest, false, None)
}

/// Write a V2 folder result and restore ownership to the invoking user when
/// the operation was relaunched through sudo.
pub fn write_digest_for_original_user(
    requested: &Path,
    digest: &str,
    original_user_sid: Option<&str>,
) -> Result<PathBuf, OutputError> {
    write_digest_internal(requested, digest, true, original_user_sid)
}

fn write_digest_internal(
    requested: &Path,
    digest: &str,
    restore_original_owner: bool,
    original_user_sid: Option<&str>,
) -> Result<PathBuf, OutputError> {
    if digest.len() != 64
        || !digest
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(OutputError::Io(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Digest must be exactly 64 lowercase hexadecimal characters.",
        )));
    }

    let path = normalize_path(requested)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut options = OpenOptions::new();
    options.write(true).create_new(true);

    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o644);
    }

    let mut file = match options.open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            return Err(OutputError::AlreadyExists(path));
        }
        Err(error) => return Err(OutputError::Io(error)),
    };

    if let Err(error) = file
        .write_all(digest.as_bytes())
        .and_then(|()| file.flush())
    {
        drop(file);
        let _ = fs::remove_file(&path);
        return Err(OutputError::Io(error));
    }
    drop(file);

    if let Err(error) = apply_output_permissions(&path, restore_original_owner, original_user_sid) {
        let _ = fs::remove_file(&path);
        return Err(OutputError::Io(error));
    }

    Ok(path)
}

/// Enforce the documented owner/other-user access policy after atomic creation.
fn apply_output_permissions(
    path: &Path,
    restore_original_owner: bool,
    original_user_sid: Option<&str>,
) -> io::Result<()> {
    let _ = (restore_original_owner, original_user_sid);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o644))?;

        // V2 folder mode restores the original invoking user's ownership after
        // sudo processing. V1 retains its frozen output behavior.
        if restore_original_owner
            && let (Some(uid), Some(gid)) =
                (std::env::var_os("SUDO_UID"), std::env::var_os("SUDO_GID"))
        {
            let status = std::process::Command::new("chown")
                .arg(format!(
                    "{}:{}",
                    uid.to_string_lossy(),
                    gid.to_string_lossy()
                ))
                .arg(path)
                .status()?;
            if !status.success() {
                return Err(io::Error::other(
                    "Could not restore output ownership to the original user.",
                ));
            }
        }
    }

    #[cfg(windows)]
    {
        use std::process::Command;
        let original_sid_from_environment = std::env::var("CFM_ORIGINAL_USER_SID").ok();
        let original_sid = original_user_sid.or(original_sid_from_environment.as_deref());
        let account = if original_sid.is_some() {
            windows_output_principal(original_sid, "")?
        } else {
            let identity = Command::new("whoami").output()?;
            if !identity.status.success() {
                return Err(io::Error::other(
                    "Could not determine the current Windows user.",
                ));
            }
            windows_output_principal(None, &String::from_utf8_lossy(&identity.stdout))?
        };

        // icacls is a Windows inbox utility. Disable inherited grants, give the
        // creating account read/write/delete, and grant Everyone read-only.
        let result = Command::new("icacls")
            .arg(path)
            .arg("/inheritance:r")
            .arg("/grant:r")
            .arg(format!("{account}:(GR,GW,DE)"))
            .arg("/grant")
            .arg("*S-1-1-0:(R)")
            .output()?;
        if !result.status.success() {
            return Err(io::Error::other(format!(
                "Could not apply the required Windows ACL: {}",
                String::from_utf8_lossy(&result.stderr).trim()
            )));
        }
    }

    Ok(())
}

#[cfg(windows)]
fn windows_output_principal(
    original_sid: Option<&str>,
    current_account: &str,
) -> io::Result<String> {
    if let Some(sid) = original_sid {
        if sid.starts_with("S-1-") {
            return Ok(format!("*{sid}"));
        }
        return Err(io::Error::other(
            "The original Windows user SID is invalid.",
        ));
    }

    let account = current_account.trim();
    if account.is_empty() {
        return Err(io::Error::other(
            "Could not determine the current Windows user.",
        ));
    }
    Ok(account.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forces_the_output_extension() {
        let path = normalize_path(Path::new("nested/result.txt")).expect("valid path");
        assert_eq!(path.file_name().expect("filename"), "result.cypherfuckme");
    }

    #[test]
    fn appends_extension_when_missing() {
        let path = normalize_path(Path::new("result")).expect("valid path");
        assert_eq!(path.file_name().expect("filename"), "result.cypherfuckme");
    }

    #[test]
    fn rejects_non_digest_content() {
        let result = write_digest(Path::new("unused"), "not-a-digest");
        assert!(matches!(result, Err(OutputError::Io(_))));
    }

    #[cfg(windows)]
    #[test]
    fn windows_folder_output_acl_prefers_the_original_user_sid() {
        assert_eq!(
            windows_output_principal(Some("S-1-5-21-1000"), "BUILTIN\\Administrator").unwrap(),
            "*S-1-5-21-1000"
        );
        assert_eq!(
            windows_output_principal(None, "DOMAIN\\User").unwrap(),
            "DOMAIN\\User"
        );
        assert!(windows_output_principal(Some("invalid"), "DOMAIN\\User").is_err());
    }

    #[cfg(windows)]
    #[test]
    fn windows_acl_grants_creator_read_write_delete_and_everyone_read() {
        use std::process::Command;

        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let directory = std::env::temp_dir().join(format!("cfm-windows-acl-{unique}"));
        fs::create_dir_all(&directory).expect("create fixture directory");
        let path =
            write_digest_for_original_user(&directory.join("acl-check"), &"a".repeat(64), None)
                .expect("write V2 output with Windows ACL");

        let identity = Command::new("whoami").output().expect("run whoami");
        assert!(identity.status.success());
        let account = String::from_utf8_lossy(&identity.stdout).trim().to_owned();

        let acl = Command::new("icacls")
            .arg(&path)
            .output()
            .expect("inspect output ACL");
        assert!(acl.status.success());
        let acl_text = String::from_utf8_lossy(&acl.stdout);
        assert!(acl_text.contains(&account), "{acl_text}");
        assert!(acl_text.contains("(R,W,D)"), "{acl_text}");
        assert!(
            acl_text.contains("Everyone:(R)") || acl_text.contains("*S-1-1-0:(R)"),
            "{acl_text}"
        );

        fs::remove_dir_all(directory).expect("remove fixture directory");
    }

    #[cfg(unix)]
    #[test]
    fn v2_folder_output_is_owned_by_the_invoking_user_without_elevation() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};

        if std::env::var_os("SUDO_UID").is_some() {
            return;
        }

        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let directory = std::env::temp_dir().join(format!("cfm-v2-owner-{unique}"));
        fs::create_dir_all(&directory).expect("create fixture directory");
        let path =
            write_digest_for_original_user(&directory.join("folder-result"), &"a".repeat(64), None)
                .expect("write V2 folder result");

        let identity = std::process::Command::new("id")
            .arg("-u")
            .output()
            .expect("run id");
        assert!(identity.status.success());
        let expected_uid = String::from_utf8_lossy(&identity.stdout)
            .trim()
            .parse::<u32>()
            .expect("parse current uid");
        let metadata = fs::metadata(&path).expect("read output metadata");
        assert_eq!(metadata.uid(), expected_uid);
        assert_eq!(metadata.permissions().mode() & 0o777, 0o644);

        fs::remove_dir_all(directory).expect("remove fixture directory");
    }

    #[test]
    fn writes_exact_digest_and_never_overwrites() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let directory = std::env::temp_dir().join(format!("cfm-output-{unique}"));
        fs::create_dir_all(&directory).expect("create fixture directory");
        let requested = directory.join("result.txt");
        let digest = "a".repeat(64);

        let path = write_digest(&requested, &digest).expect("write digest");
        assert_eq!(path.file_name().expect("filename"), "result.cypherfuckme");
        assert_eq!(fs::read_to_string(&path).expect("read output"), digest);

        let collision = write_digest(&requested, &"b".repeat(64));
        assert!(matches!(collision, Err(OutputError::AlreadyExists(_))));
        assert_eq!(
            fs::read_to_string(&path).expect("read preserved output"),
            "a".repeat(64)
        );

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&path).expect("metadata").permissions().mode() & 0o777,
                0o644
            );
        }

        fs::remove_dir_all(directory).expect("remove fixture directory");
    }
}
