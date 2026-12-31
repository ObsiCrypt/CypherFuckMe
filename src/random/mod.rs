// Copyright (c) 2026 ObsiCrypt (Montassar ben Moussa ben Mouhamed Marzouki)

//! Random sampling abstraction backed by the approved rand crate.
//! Normative behavior: docs/RANDOM_ENGINE.md.

/// Supplies uniformly distributed values from inclusive integer ranges.
///
/// Tests can provide a scripted implementation; production uses ThreadRandom.
pub trait RandomSource {
    fn range_usize(&mut self, low: usize, high: usize) -> usize;
}

/// Production random source backed by rand's thread-local generator.
#[derive(Debug, Default)]
pub struct ThreadRandom;

impl RandomSource for ThreadRandom {
    fn range_usize(&mut self, low: usize, high: usize) -> usize {
        use rand::Rng;
        let mut rng = rand::rng();
        rng.random_range(low..=high)
    }
}

#[cfg(test)]
pub(crate) mod test_support {
    use super::RandomSource;
    use std::collections::VecDeque;

    pub struct ScriptedRandom {
        values: VecDeque<usize>,
    }

    impl ScriptedRandom {
        pub fn new(values: impl IntoIterator<Item = usize>) -> Self {
            Self {
                values: values.into_iter().collect(),
            }
        }
    }

    impl RandomSource for ScriptedRandom {
        fn range_usize(&mut self, low: usize, high: usize) -> usize {
            let value = self.values.pop_front().expect("scripted RNG exhausted");
            assert!(
                (low..=high).contains(&value),
                "scripted RNG value outside requested range"
            );
            value
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn production_rng_respects_inclusive_bounds() {
        let mut random = ThreadRandom;
        for _ in 0..10_000 {
            let value = random.range_usize(3, 7);
            assert!((3..=7).contains(&value));
        }
    }

    #[test]
    fn production_rng_supports_single_value_ranges() {
        let mut random = ThreadRandom;
        for _ in 0..100 {
            assert_eq!(random.range_usize(5, 5), 5);
        }
    }
}
