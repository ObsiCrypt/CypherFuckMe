// Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)

//! Raw-byte reading for an individual file.

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct PreparedFile {
    file: File,
    first_byte: u8,
    path: PathBuf,
}

impl PreparedFile {
    #[cfg(test)]
    pub fn read_all(self) -> Result<Vec<u8>, String> {
        self.read_all_with_cancel(|| false)
    }

    pub fn read_all_with_cancel<C: FnMut() -> bool>(
        mut self,
        mut is_cancelled: C,
    ) -> Result<Vec<u8>, String> {
        let mut bytes = Vec::new();
        bytes.push(self.first_byte);
        let mut buffer = [0u8; 64 * 1024];

        loop {
            if is_cancelled() {
                return Err("Operation cancelled by user.".to_owned());
            }
            let count = self.file.read(&mut buffer).map_err(|error| {
                format!(
                    "Could not read input file '{}': {error}",
                    self.path.display()
                )
            })?;
            if count == 0 {
                break;
            }
            bytes.extend_from_slice(&buffer[..count]);
        }

        Ok(bytes)
    }
}

/// Open and validate that the input file is readable and non-empty before
/// progress begins. The first byte is retained for the later full read.
pub fn prepare_file(path: &Path) -> Result<PreparedFile, String> {
    let mut file = File::open(path)
        .map_err(|error| format!("Could not read input file '{}': {error}", path.display()))?;
    let mut first = [0u8; 1];
    match file.read(&mut first) {
        Ok(0) => return Err("Empty input is not allowed.".to_owned()),
        Ok(_) => {}
        Err(error) => {
            return Err(format!(
                "Could not read input file '{}': {error}",
                path.display()
            ));
        }
    }

    Ok(PreparedFile {
        file,
        first_byte: first[0],
        path: path.to_path_buf(),
    })
}

#[cfg(test)]
pub fn read_file(path: &Path) -> Result<Vec<u8>, String> {
    prepare_file(path)?.read_all()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn reads_raw_file_bytes() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!("cfm-input-{unique}.bin"));
        let expected = [0x00, 0xFF, 0x41, 0x80];
        fs::write(&path, expected).expect("write fixture");

        let actual = read_file(&path).expect("read fixture");
        let _ = fs::remove_file(&path);

        assert_eq!(actual, expected);
    }

    #[test]
    fn prepared_file_retains_first_byte_and_reads_remaining_bytes() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!("cfm-prepared-{unique}.bin"));
        fs::write(&path, [0x00, 0xFF, 0x41, 0x80]).expect("write fixture");

        let actual = prepare_file(&path)
            .expect("prepare file")
            .read_all()
            .expect("read prepared file");
        let _ = fs::remove_file(&path);

        assert_eq!(actual, [0x00, 0xFF, 0x41, 0x80]);
    }

    #[test]
    fn prepared_file_read_supports_cooperative_cancellation() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!("cfm-cancel-read-{unique}.bin"));
        fs::write(&path, [0x41, 0x42, 0x43]).expect("write fixture");

        let error = prepare_file(&path)
            .expect("prepare file")
            .read_all_with_cancel(|| true)
            .expect_err("cancelled read must stop");
        let _ = fs::remove_file(&path);

        assert_eq!(error, "Operation cancelled by user.");
    }

    #[test]
    fn rejects_zero_byte_file_before_processing() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!("cfm-empty-{unique}.bin"));
        fs::write(&path, []).expect("write empty fixture");

        let error = prepare_file(&path).expect_err("empty file must fail");
        let _ = fs::remove_file(&path);

        assert_eq!(error, "Empty input is not allowed.");
    }
}
