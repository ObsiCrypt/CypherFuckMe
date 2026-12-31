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
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "Output path cannot be empty."));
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
    if digest.len() != 64
        || !digest.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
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

    if let Err(error) = file.write_all(digest.as_bytes()).and_then(|()| file.flush()) {
        drop(file);
        let _ = fs::remove_file(&path);
        return Err(OutputError::Io(error));
    }

    Ok(path)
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
}
