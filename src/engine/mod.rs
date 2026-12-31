// Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)

//! Six-stage transformation pipeline.
//! Normative behavior: docs/ALGORITHM_SPECIFICATION.md.

use crate::random::RandomSource;

/// Variant that checks cancellation within potentially long-running stages.
pub fn transform_with_progress_and_cancel<R, F, C>(
    input: &[u8],
    random: &mut R,
    mut on_stage_complete: F,
    mut is_cancelled: C,
) -> Result<String, String>
where
    R: RandomSource,
    F: FnMut(usize),
    C: FnMut() -> bool,
{
    if input.is_empty() {
        return Err("Empty input is not allowed.".to_owned());
    }

    let bits = bytes_to_bits_with_cancel(input, &mut is_cancelled)?;
    check_cancelled(&mut is_cancelled)?;

    let step_one_result = step_one(bits, random, &mut is_cancelled)?;
    on_stage_complete(1);

    let decimal = step_two_with_cancel(&step_one_result, &mut is_cancelled)?;
    check_cancelled(&mut is_cancelled)?;
    on_stage_complete(2);

    let divided = step_three_with_cancel(&decimal, &mut is_cancelled)?;
    check_cancelled(&mut is_cancelled)?;
    on_stage_complete(3);

    let replaced = step_four(&divided, random, &mut is_cancelled)?;
    on_stage_complete(4);

    let randomized = step_five(&replaced, random, &mut is_cancelled)?;
    on_stage_complete(5);

    check_cancelled(&mut is_cancelled)?;
    let digest = step_six(&randomized, &mut is_cancelled)?;
    on_stage_complete(6);

    Ok(digest)
}

fn step_six<C: FnMut() -> bool>(value: &str, is_cancelled: &mut C) -> Result<String, String> {
    let mut hasher = blake3::Hasher::new();
    for chunk in value.as_bytes().chunks(64 * 1024) {
        check_cancelled(is_cancelled)?;
        hasher.update(chunk);
    }
    check_cancelled(is_cancelled)?;
    Ok(hasher.finalize().to_hex().to_string())
}

fn check_cancelled<C: FnMut() -> bool>(is_cancelled: &mut C) -> Result<(), String> {
    if is_cancelled() {
        Err("Operation cancelled by user.".to_owned())
    } else {
        Ok(())
    }
}

#[cfg(test)]
fn bytes_to_bits(input: &[u8]) -> Vec<u8> {
    bytes_to_bits_with_cancel(input, &mut || false).expect("non-cancelled bit conversion")
}

fn bytes_to_bits_with_cancel<C: FnMut() -> bool>(
    input: &[u8],
    is_cancelled: &mut C,
) -> Result<Vec<u8>, String> {
    let capacity = input
        .len()
        .checked_mul(8)
        .ok_or_else(|| "Input is too large to convert to bits.".to_owned())?;
    let mut bits = Vec::with_capacity(capacity);
    for (index, byte) in input.iter().enumerate() {
        if index % 4096 == 0 {
            check_cancelled(is_cancelled)?;
        }
        for shift in (0..8).rev() {
            bits.push((byte >> shift) & 1);
        }
    }
    Ok(bits)
}

fn step_one<R: RandomSource, C: FnMut() -> bool>(
    mut bits: Vec<u8>,
    random: &mut R,
    is_cancelled: &mut C,
) -> Result<Vec<u8>, String> {
    let original_bit_count = bits.len();
    let iterations = random.range_usize(original_bit_count / 2, original_bit_count);

    let mut remaining = iterations;
    while remaining > 0 {
        check_cancelled(is_cancelled)?;

        // An alternating stream consists entirely of one-bit runs. Step One
        // complements it, so the state has an exact two-pass cycle. Fast-forward
        // the remaining passes without changing the specified result.
        let alternating = is_alternating(&bits, is_cancelled)?;
        if alternating {
            if remaining % 2 == 1 {
                for bit in &mut bits {
                    *bit ^= 1;
                }
            }
            break;
        }

        if let Some(fast_forwarded) = fast_forward_zero_pair_suffix(&bits, remaining, is_cancelled)?
        {
            bits = fast_forwarded;
            break;
        }

        bits = reduce_runs_once_with_cancel(&bits, is_cancelled)?;
        remaining -= 1;
    }

    Ok(bits)
}

fn fast_forward_zero_pair_suffix<C: FnMut() -> bool>(
    bits: &[u8],
    remaining: usize,
    is_cancelled: &mut C,
) -> Result<Option<Vec<u8>>, String> {
    if bits.len() < 2 || bits[bits.len() - 2] != 0 || bits[bits.len() - 1] != 0 {
        return Ok(None);
    }

    for (index, pair) in bits[..bits.len() - 1].windows(2).enumerate() {
        if index % 4096 == 0 {
            check_cancelled(is_cancelled)?;
        }
        if pair[0] == pair[1] {
            return Ok(None);
        }
    }

    let passes_to_single_zero = bits.len() - 1;
    if remaining >= passes_to_single_zero {
        let extra_passes = remaining - passes_to_single_zero;
        return Ok(Some(vec![(extra_passes % 2) as u8]));
    }

    let output_len = bits.len() - remaining;
    let prefix_len = output_len - 1;
    let mut output = Vec::with_capacity(output_len);
    for (index, bit) in bits[..prefix_len].iter().enumerate() {
        if index % 4096 == 0 {
            check_cancelled(is_cancelled)?;
        }
        output.push(if remaining % 2 == 1 { *bit ^ 1 } else { *bit });
    }
    output.push(0);
    Ok(Some(output))
}

fn is_alternating<C: FnMut() -> bool>(bits: &[u8], is_cancelled: &mut C) -> Result<bool, String> {
    if bits.len() <= 1 {
        return Ok(true);
    }
    for (index, pair) in bits.windows(2).enumerate() {
        if index % 4096 == 0 {
            check_cancelled(is_cancelled)?;
        }
        if pair[0] == pair[1] {
            return Ok(false);
        }
    }
    Ok(true)
}

#[cfg(test)]
fn reduce_runs_once(bits: &[u8]) -> Vec<u8> {
    reduce_runs_once_with_cancel(bits, &mut || false).expect("non-cancelled run reduction")
}

fn reduce_runs_once_with_cancel<C: FnMut() -> bool>(
    bits: &[u8],
    is_cancelled: &mut C,
) -> Result<Vec<u8>, String> {
    let mut next = Vec::with_capacity(bits.len());
    let mut index = 0;

    while index < bits.len() {
        if index % 4096 == 0 {
            check_cancelled(is_cancelled)?;
        }
        let bit = bits[index];
        let mut end = index + 1;
        while end < bits.len() && bits[end] == bit {
            end += 1;
            if end % 4096 == 0 {
                check_cancelled(is_cancelled)?;
            }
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

    Ok(next)
}

#[cfg(test)]
fn step_two(bits: &[u8]) -> String {
    step_two_with_cancel(bits, &mut || false).expect("non-cancelled Step Two")
}

fn step_two_with_cancel<C: FnMut() -> bool>(
    bits: &[u8],
    is_cancelled: &mut C,
) -> Result<String, String> {
    let mut output = String::new();
    for (index, group) in bits.chunks(8).enumerate() {
        if index % 4096 == 0 {
            check_cancelled(is_cancelled)?;
        }
        let mut value = 0u16;
        for bit in group {
            value = (value << 1) | u16::from(*bit);
        }
        output.push_str(&value.to_string());
    }
    Ok(output)
}

#[cfg(test)]
fn step_three(decimal: &str) -> String {
    step_three_with_cancel(decimal, &mut || false).expect("non-cancelled Step Three")
}

fn step_three_with_cancel<C: FnMut() -> bool>(
    decimal: &str,
    is_cancelled: &mut C,
) -> Result<String, String> {
    let bytes = decimal.as_bytes();
    let mut output = String::new();

    for (index, group) in bytes.chunks(3).enumerate() {
        if index % 4096 == 0 {
            check_cancelled(is_cancelled)?;
        }
        if group.len() == 3 {
            let value = (u16::from(group[0] - b'0') * 100)
                + (u16::from(group[1] - b'0') * 10)
                + u16::from(group[2] - b'0');
            output.push_str(&(value / 4).to_string());
        } else {
            output.push_str(std::str::from_utf8(group).expect("decimal digits are ASCII"));
        }
    }

    Ok(output)
}

fn step_four<R: RandomSource, C: FnMut() -> bool>(
    digits: &str,
    random: &mut R,
    is_cancelled: &mut C,
) -> Result<String, String> {
    let mut output = String::with_capacity(digits.len());
    for character in digits.chars() {
        check_cancelled(is_cancelled)?;
        let original = character
            .to_digit(10)
            .expect("Step Three emits decimal digits") as usize;
        let replacement = loop {
            check_cancelled(is_cancelled)?;
            let candidate = random.range_usize(1, 9);
            if candidate != original {
                break candidate;
            }
        };
        output.push(char::from_digit(replacement as u32, 10).expect("replacement is a digit"));
    }
    Ok(output)
}

fn step_five<R: RandomSource, C: FnMut() -> bool>(
    digits: &str,
    random: &mut R,
    is_cancelled: &mut C,
) -> Result<String, String> {
    let mut output = String::new();

    for character in digits.chars() {
        check_cancelled(is_cancelled)?;
        let digit = character
            .to_digit(10)
            .expect("Step Four emits decimal digits") as usize;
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

    Ok(output)
}

fn is_prime(value: usize) -> bool {
    if value < 2 {
        return false;
    }
    if value == 2 {
        return true;
    }
    if value.is_multiple_of(2) {
        return false;
    }

    let mut divisor = 3;
    while divisor <= value / divisor {
        if value.is_multiple_of(divisor) {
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
        assert_eq!(step_two(&[0, 1, 0, 0, 0, 0, 0, 1, 1, 1]), "653");
    }

    #[test]
    fn step_three_divides_complete_groups_and_preserves_short_tail() {
        assert_eq!(step_three("65667123456"), "1641675856");
        assert_eq!(step_three("12345"), "3045");
    }

    #[test]
    fn step_four_replaces_each_digit_with_a_different_value() {
        let mut random = crate::random::test_support::ScriptedRandom::new([1, 2, 3, 4]);
        assert_eq!(
            step_four("0123", &mut random, &mut || false).expect("not cancelled"),
            "1234"
        );
    }

    #[test]
    fn step_five_applies_all_selected_operations() {
        let mut random = crate::random::test_support::ScriptedRandom::new([1, 2, 3, 4, 15, 5, 6]);
        assert_eq!(
            step_five("123456", &mut random, &mut || false).expect("not cancelled"),
            "1bC1329"
        );
    }

    #[test]
    fn step_one_maps_zero_and_one_run_lengths_by_the_specification() {
        assert_eq!(reduce_runs_once(&[0, 0]), vec![0]);
        assert_eq!(reduce_runs_once(&[0, 0, 0]), vec![1]);
        assert_eq!(reduce_runs_once(&[1]), vec![0]);
        assert_eq!(reduce_runs_once(&[1, 1]), vec![1]);
        assert_eq!(reduce_runs_once(&[1, 1, 1]), vec![1]);
        assert_eq!(reduce_runs_once(&[1, 1, 1, 1]), vec![0]);
        assert_eq!(reduce_runs_once(&[1, 1, 1, 1, 1]), vec![1]);
        assert_eq!(reduce_runs_once(&[1, 1, 1, 1, 1, 1]), vec![0]);
    }

    #[test]
    fn step_one_fast_forwards_alternating_two_cycle_with_exact_parity() {
        let alternating = vec![0, 1, 0, 1, 0, 1, 0, 1];
        let mut odd_random = crate::random::test_support::ScriptedRandom::new([7]);
        let odd = step_one(alternating.clone(), &mut odd_random, &mut || false)
            .expect("odd iteration count");
        assert_eq!(odd, vec![1, 0, 1, 0, 1, 0, 1, 0]);

        let mut even_random = crate::random::test_support::ScriptedRandom::new([8]);
        let even = step_one(alternating.clone(), &mut even_random, &mut || false)
            .expect("even iteration count");
        assert_eq!(even, alternating);
    }

    #[test]
    fn step_six_hashes_exact_utf8_bytes_with_blake3_256() {
        assert_eq!(
            step_six("abc", &mut || false).expect("hash should complete"),
            "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85"
        );
        assert_eq!(
            step_six("é", &mut || false)
                .expect("hash should complete")
                .len(),
            64
        );
    }

    #[test]
    fn optimized_step_one_matches_naive_passes_for_all_short_bit_streams() {
        for length in 1usize..=12 {
            for pattern in 0usize..(1usize << length) {
                let original: Vec<u8> = (0..length)
                    .map(|position| ((pattern >> position) & 1) as u8)
                    .collect();
                for iterations in (length / 2)..=length {
                    let mut expected = original.clone();
                    for _ in 0..iterations {
                        expected = reduce_runs_once(&expected);
                    }

                    let mut random = crate::random::test_support::ScriptedRandom::new([iterations]);
                    let actual = step_one(original.clone(), &mut random, &mut || false)
                        .expect("optimized Step One should complete");
                    assert_eq!(
                        actual, expected,
                        "length={length}, pattern={pattern}, iterations={iterations}"
                    );
                }
            }
        }
    }

    #[test]
    fn step_one_fast_forwards_large_alternating_prefix_with_zero_pair_suffix() {
        let length = 100_000usize;
        let mut bits: Vec<u8> = (0..length - 2).map(|index| (index % 2) as u8).collect();
        bits.extend([0, 0]);

        let mut random = crate::random::test_support::ScriptedRandom::new([length]);
        assert_eq!(
            step_one(bits, &mut random, &mut || false).expect("suffix cycle should complete"),
            vec![1]
        );
    }

    #[test]
    fn step_one_does_not_stop_early_when_only_one_bit_remains() {
        let mut random = crate::random::test_support::ScriptedRandom::new([1]);
        assert_eq!(
            step_one(vec![0], &mut random, &mut || false).expect("one pass"),
            vec![1]
        );
    }

    #[test]
    fn step_two_preserves_leading_zero_value_and_short_tail_rules() {
        assert_eq!(step_two(&[0, 0, 0, 0, 0, 0, 0, 1]), "1");
        assert_eq!(step_two(&[1, 1, 1, 1, 1, 1, 1]), "127");
    }

    #[test]
    fn step_three_handles_zero_and_maximum_complete_groups() {
        assert_eq!(step_three("000999"), "0249");
        assert_eq!(step_three("1234"), "304");
    }

    #[test]
    fn step_four_replaces_all_digit_values_and_redraws_matches() {
        let mut random = crate::random::test_support::ScriptedRandom::new([
            1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 1,
        ]);
        assert_eq!(
            step_four("0123456789", &mut random, &mut || false).expect("not cancelled"),
            "1234567891"
        );
    }

    #[test]
    fn step_five_covers_full_prime_mapping_and_hexadecimal_boundaries() {
        let mut prime_random =
            crate::random::test_support::ScriptedRandom::new([6, 6, 6, 6, 6, 6, 6, 6, 6]);
        assert_eq!(
            step_five("123456789", &mut prime_random, &mut || false).expect("prime mapping"),
            "71317192329313741"
        );

        let mut hex_random = crate::random::test_support::ScriptedRandom::new([4, 0, 4, 15]);
        assert_eq!(
            step_five("19", &mut hex_random, &mut || false).expect("hex boundaries"),
            "0118"
        );
    }

    #[test]
    fn step_one_selects_iteration_count_once_and_reuses_it() {
        let mut random = crate::random::test_support::ScriptedRandom::new([4]);
        let result = step_one(vec![0, 1, 0, 0, 0, 0, 0, 1], &mut random, &mut || false)
            .expect("step one should complete");
        assert_eq!(result, vec![0, 1, 0, 1]);
    }

    #[test]
    fn step_four_redraws_when_the_candidate_matches_the_original() {
        let mut random = crate::random::test_support::ScriptedRandom::new([1, 9]);
        assert_eq!(step_four("1", &mut random, &mut || false).unwrap(), "9");
    }

    #[test]
    fn blake3_uses_the_standard_256_bit_empty_input_vector() {
        assert_eq!(
            blake3::hash(b"").to_hex().as_str(),
            "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
        );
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
            transform_with_progress_and_cancel(&[], &mut random, |_| {}, || false)
                .expect_err("empty input must fail"),
            "Empty input is not allowed."
        );
    }

    #[test]
    fn cancellation_is_checked_inside_large_stage_loops() {
        let input = vec![0u8; 8192];
        let mut checks = 0;
        let mut cancel_after_first_check = || {
            checks += 1;
            checks > 1
        };
        assert_eq!(
            bytes_to_bits_with_cancel(&input, &mut cancel_after_first_check)
                .expect_err("large bit conversion should cancel"),
            "Operation cancelled by user."
        );

        let bits = vec![0u8; 8 * 8192];
        let mut checks = 0;
        let mut cancel_after_first_check = || {
            checks += 1;
            checks > 1
        };
        assert_eq!(
            step_two_with_cancel(&bits, &mut cancel_after_first_check)
                .expect_err("large Step Two should cancel"),
            "Operation cancelled by user."
        );

        let decimal = "1".repeat(3 * 8192);
        let mut checks = 0;
        let mut cancel_after_first_check = || {
            checks += 1;
            checks > 1
        };
        assert_eq!(
            step_three_with_cancel(&decimal, &mut cancel_after_first_check)
                .expect_err("large Step Three should cancel"),
            "Operation cancelled by user."
        );

        let hash_input = "a".repeat(128 * 1024);
        let mut checks = 0;
        let mut cancel_after_first_check = || {
            checks += 1;
            checks > 1
        };
        assert_eq!(
            step_six(&hash_input, &mut cancel_after_first_check)
                .expect_err("large Step Six should cancel"),
            "Operation cancelled by user."
        );
    }

    #[test]
    fn cancellation_is_reported_without_running_the_pipeline() {
        let mut random = crate::random::test_support::ScriptedRandom::new([]);
        let result = transform_with_progress_and_cancel(&[0x41], &mut random, |_| {}, || true);
        assert_eq!(
            result.expect_err("cancellation should stop the operation"),
            "Operation cancelled by user."
        );
    }

    #[test]
    fn reports_six_completed_stages_in_order() {
        let mut random =
            crate::random::test_support::ScriptedRandom::new([4, 1, 2, 3, 4, 15, 5, 6]);
        let mut stages = Vec::new();
        transform_with_progress_and_cancel(
            &[0x41],
            &mut random,
            |stage| stages.push(stage),
            || false,
        )
        .expect("pipeline should complete");
        assert_eq!(stages, vec![1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn v2_step_one_prints_deterministic_result_to_terminal() {
        let folder_bytes = [0x41, 0x42];
        let input_bits = bytes_to_bits(&folder_bytes);
        let mut random = crate::random::test_support::ScriptedRandom::new([8]);
        let output_bits = step_one(input_bits.clone(), &mut random, &mut || false)
            .expect("Step One should complete");
        let input_text = input_bits.iter().map(u8::to_string).collect::<String>();
        let output_text = output_bits.iter().map(u8::to_string).collect::<String>();

        println!("V2 STEP 1 — RUN REDUCTION");
        println!("Input binary: {input_text}");
        println!("Selected iteration count: 8");
        println!("Step 1 result: {output_text}");

        assert_eq!(input_text, "0100000101000010");
        assert_eq!(output_text, "0101010");
    }

    #[test]
    fn v2_step_two_prints_deterministic_result_to_terminal() {
        let input_bits = [0, 1, 0, 1, 0, 1, 0];
        let output_decimal = step_two(&input_bits);
        let input_text = input_bits.iter().map(u8::to_string).collect::<String>();

        println!("V2 STEP 2 — BINARY TO DECIMAL");
        println!("Input bits: {input_text}");
        println!("Step 2 result: {output_decimal}");

        assert_eq!(input_text, "0101010");
        assert_eq!(output_decimal, "42");
    }
    #[test]
    fn v2_step_three_prints_deterministic_result_to_terminal() {
        let folder_pipeline_input = "42";
        let folder_pipeline_result = step_three(folder_pipeline_input);
        let division_fixture = "123456";
        let division_result = step_three(division_fixture);

        println!("V2 STEP 3 — THREE-DIGIT GROUPS");
        println!("Folder pipeline input: {folder_pipeline_input}");
        println!("Folder pipeline result: {folder_pipeline_result}");
        println!("Division fixture: {division_fixture}");
        println!("Division result: {division_result}");

        assert_eq!(folder_pipeline_result, "42");
        assert_eq!(division_result, "30114");
    }
    #[test]
    fn v2_step_four_prints_deterministic_result_to_terminal() {
        let input_digits = "012";
        let mut random = crate::random::test_support::ScriptedRandom::new([1, 2, 3]);
        let output_digits =
            step_four(input_digits, &mut random, &mut || false).expect("Step Four should complete");

        println!("V2 STEP 4 — DIGIT REPLACEMENT");
        println!("Input digits: {input_digits}");
        println!("Replacement digits: {output_digits}");

        assert_eq!(output_digits, "123");
        assert!(
            input_digits
                .chars()
                .zip(output_digits.chars())
                .all(|(original, replacement)| original != replacement)
        );
    }
    #[test]
    fn v2_step_five_prints_deterministic_result_to_terminal() {
        let input_digits = "123";
        let mut random = crate::random::test_support::ScriptedRandom::new([2, 2, 2]);
        let output_text =
            step_five(input_digits, &mut random, &mut || false).expect("Step Five should complete");

        println!("V2 STEP 5 — RANDOM DIGIT OPERATIONS");
        println!("Input digits: {input_digits}");
        println!("Selected operation: lowercase rank mapping");
        println!("Step 5 result: {output_text}");

        assert_eq!(output_text, "abc");
    }
    #[test]
    fn v2_step_six_prints_blake3_digest_to_terminal() {
        let step_five_output = "abc";
        let digest = step_six(step_five_output, &mut || false).expect("Step Six should complete");

        println!("V2 STEP 6 — BLAKE3-256");
        println!("Step 5 input: {step_five_output}");
        println!("Step 6 digest: {digest}");

        assert_eq!(
            digest,
            "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85"
        );
        assert_eq!(digest.len(), 64);
        assert!(
            digest
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        );
    }
    #[test]
    fn v2_folder_bytes_complete_the_full_six_stage_pipeline() {
        let folder_bytes = [0x41, 0x42];
        let mut random = crate::random::test_support::ScriptedRandom::new([8, 1, 3, 2, 2]);
        let mut completed_stages = Vec::new();

        let digest = transform_with_progress_and_cancel(
            &folder_bytes,
            &mut random,
            |stage| completed_stages.push(stage),
            || false,
        )
        .expect("V2 folder byte stream should complete all six stages");

        println!("V2 FULL FOLDER PIPELINE");
        println!("Input bytes (hex): {:02X?}", folder_bytes);
        println!("Completed stages: {completed_stages:?}");
        println!("Final BLAKE3-256 digest: {digest}");

        assert_eq!(completed_stages, vec![1, 2, 3, 4, 5, 6]);
        assert_eq!(digest.len(), 64);
        assert!(
            digest
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        );
    }
}
