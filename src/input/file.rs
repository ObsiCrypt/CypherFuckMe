// Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)

//! Raw-byte reading for an individual file.

use std::fs;
use std::path::Path;

pub fn read_file(path: &Path) -> Result<Vec<u8>, String> {
    let bytes = fs::read(path).map_err(|error| {
        format!("Could not read input file '{}': {error}", path.display())
    })?;

    if bytes.is_empty() {
        return Err("Empty input is not allowed.".to_owned());
    }

    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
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
    fn rejects_zero_byte_file() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!("cfm-empty-{unique}.bin"));
        fs::write(&path, []).expect("write empty fixture");

        let error = read_file(&path).expect_err("empty file must fail");
        let _ = fs::remove_file(&path);

        assert_eq!(error, "Empty input is not allowed.");
    }
}
