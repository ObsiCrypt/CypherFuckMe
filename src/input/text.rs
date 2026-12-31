// Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)

//! UTF-8 preparation for direct text input.

pub fn validate_text(value: &str) -> Result<(), String> {
    if value.is_empty() {
        return Err("Empty input is not allowed.".to_owned());
    }
    Ok(())
}

pub fn prepare_text(value: &str) -> Result<Vec<u8>, String> {
    validate_text(value)?;
    Ok(value.as_bytes().to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_text_as_utf8() {
        assert_eq!(
            prepare_text("Aé").expect("valid text"),
            vec![0x41, 0xC3, 0xA9]
        );
    }

    #[test]
    fn rejects_empty_text() {
        assert_eq!(
            prepare_text("").expect_err("empty input must fail"),
            "Empty input is not allowed."
        );
    }
}
