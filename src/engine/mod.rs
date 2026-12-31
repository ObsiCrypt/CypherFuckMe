// Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)

//! Six-stage transformation pipeline.
//! Normative behavior: docs/ALGORITHM_SPECIFICATION.md.

use crate::random::RandomSource;

/// Transforms non-empty input bytes and returns the lowercase BLAKE3-256 hex digest.
pub fn transform<R: RandomSource>(
    input: &[u8],
    random: &mut R,
) -> Result<String, String> {
    transform_with_progress(input, random, |_| {})
}

/// Transforms input and reports completion of each of the six algorithm stages.
pub fn transform_with_progress<R, F>(
    input: &[u8],
    random: &mut R,
    mut on_stage_complete: F,
) -> Result<String, String>
where
    R: RandomSource,
    F: FnMut(usize),
{
    if input.is_empty() {
        return Err("Empty input is not allowed.".to_owned());
    }

    let bits = bytes_to_bits(input);

    let step_one_result = step_one(bits, random);
    on_stage_complete(1);

    let decimal = step_two(&step_one_result);
    on_stage_complete(2);

    let divided = step_three(&decimal);
    on_stage_complete(3);

    let replaced = step_four(&divided, random);
    on_stage_complete(4);

    let randomized = step_five(&replaced, random);
    on_stage_complete(5);

    let digest = blake3::hash(randomized.as_bytes()).to_hex().to_string();
    on_stage_complete(6);

    Ok(digest)
}

fn bytes_to_bits(input: &[u8]) -> Vec<u8> {
    let mut bits = Vec::with_capacity(input.len() * 8);
    for byte in input {
        for shift in (0..8).rev() {
            bits.push((byte >> shift) & 1);
        }
    }
    bits
}

fn step_one<R: RandomSource>(mut bits: Vec<u8>, random: &mut R) -> Vec<u8> {
    let original_bit_count = bits.len();
    let iterations = random.range_usize(original_bit_count / 2, original_bit_count);

    for _ in 0..iterations {
        bits = reduce_runs_once(&bits);
    }

    bits
}

fn reduce_runs_once(bits: &[u8]) -> Vec<u8> {
    let mut next = Vec::with_capacity(bits.len());
    let mut index = 0;

    while index < bits.len() {
        let bit = bits[index];
        let mut end = index + 1;
        while end < bits.len() && bits[end] == bit {
            end += 1;
        }

        let run_length = end - index;
        let output = if bit == 0 {
            u8::from(run_length % 2 == 1)
        } else {
            u8::from(is_prime(run_length))
        };
        next.push(output);
        index = end;
    }

    next
}

fn step_two(bits: &[u8]) -> String {
    let mut output = String::new();
    for group in bits.chunks(8) {
        let mut value = 0u16;
        for bit in group {
            value = (value << 1) | u16::from(*bit);
        }
        output.push_str(&value.to_string());
    }
    output
}

fn step_three(decimal: &str) -> String {
    let bytes = decimal.as_bytes();
    let mut output = String::new();

    for group in bytes.chunks(3) {
        if group.len() == 3 {
            let value = (u16::from(group[0] - b'0') * 100)
                + (u16::from(group[1] - b'0') * 10)
                + u16::from(group[2] - b'0');
            output.push_str(&(value / 4).to_string());
        } else {
            output.push_str(std::str::from_utf8(group).expect("decimal digits are ASCII"));
        }
    }

    output
}

fn step_four<R: RandomSource>(digits: &str, random: &mut R) -> String {
    let mut output = String::with_capacity(digits.len());
    for character in digits.chars() {
        let original = character.to_digit(10).expect("Step Three emits decimal digits") as usize;
        let replacement = loop {
            let candidate = random.range_usize(1, 9);
            if candidate != original {
                break candidate;
            }
        };
        output.push(char::from_digit(replacement as u32, 10).expect("replacement is a digit"));
    }
    output
}

fn step_five<R: RandomSource>(digits: &str, random: &mut R) -> String {
    let mut output = String::new();

    for character in digits.chars() {
        let digit = character.to_digit(10).expect("Step Four emits decimal digits") as usize;
        match random.range_usize(1, 6) {
            1 => output.push(character),
            2 => output.push(char::from(b'a' + (digit as u8 - 1))),
            3 => output.push(char::from(b'A' + (digit as u8 - 1))),
            4 => {
                let addend = random.range_usize(0, 15);
                output.push_str(&format!("{:02X}", digit + addend));
            }
            5 => {}
            6 => {
                const PRIME_BY_RANK: [usize; 9] = [7, 13, 17, 19, 23, 29, 31, 37, 41];
                output.push_str(&PRIME_BY_RANK[digit - 1].to_string());
            }
            _ => unreachable!("random source must respect requested inclusive range"),
        }
    }

    output
}

fn is_prime(value: usize) -> bool {
    if value < 2 {
        return false;
    }
    if value == 2 {
        return true;
    }
    if value % 2 == 0 {
        return false;
    }

    let mut divisor = 3;
    while divisor <= value / divisor {
        if value % divisor == 0 {
            return false;
        }
        divisor += 2;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_bytes_to_most_significant_bit_first() {
        assert_eq!(bytes_to_bits(&[0b0100_0001]), vec![0, 1, 0, 0, 0, 0, 0, 1]);
    }

    #[test]
    fn step_one_reduces_each_maximal_run_once_per_pass() {
        assert_eq!(
            reduce_runs_once(&[0, 0, 0, 1, 1, 0, 0, 0, 0]),
            vec![1, 1, 0]
        );
    }

    #[test]
    fn step_two_converts_short_final_group_without_padding() {
        assert_eq!(step_two(&[0, 1, 0, 0, 0, 0, 0, 1, 1, 1]), "657");
    }

    #[test]
    fn step_three_divides_complete_groups_and_preserves_short_tail() {
        assert_eq!(step_three("65667123456"), "1641675856");
        assert_eq!(step_three("12345"), "3045");
    }

    #[test]
    fn step_four_replaces_each_digit_with_a_different_value() {
        let mut random = crate::random::test_support::ScriptedRandom::new([1, 2, 3, 4]);
        assert_eq!(step_four("0123", &mut random), "1234");
    }

    #[test]
    fn step_five_applies_all_selected_operations() {
        let mut random = crate::random::test_support::ScriptedRandom::new([1, 2, 3, 4, 15, 5, 6]);
        assert_eq!(step_five("123456", &mut random), "1bC1329");
    }

    #[test]
    fn prime_definition_excludes_one() {
        assert!(!is_prime(1));
        assert!(is_prime(2));
        assert!(is_prime(37));
        assert!(!is_prime(49));
    }

    #[test]
    fn rejects_empty_input() {
        let mut random = crate::random::test_support::ScriptedRandom::new([]);
        assert_eq!(
            transform(&[], &mut random).expect_err("empty input must fail"),
            "Empty input is not allowed."
        );
    }

    #[test]
    fn reports_six_completed_stages_in_order() {
        let mut random = crate::random::test_support::ScriptedRandom::new([4, 1, 2, 3, 4, 15, 5, 6]);
        let mut stages = Vec::new();
        let _ = transform_with_progress(&[0x41], &mut random, |stage| stages.push(stage));
        assert_eq!(stages, vec![1, 2, 3, 4, 5, 6]);
    }
}
