use super::Sequence;
use num_traits::{FromPrimitive, Zero};
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArithmeticSequence<T> {
    first: T,
    difference: T,
}

impl<T> ArithmeticSequence<T> {
    #[must_use]
    pub fn new(first: T, difference: T) -> Self {
        Self { first, difference }
    }
}

impl<T> Sequence for ArithmeticSequence<T>
where
    T: Copy + FromPrimitive + Add<Output = T> + Mul<Output = T>,
{
    type Item = T;

    fn nth(&self, n: usize) -> T {
        self.first + T::from_usize(n).unwrap() * self.difference
    }
}

impl<T> ArithmeticSequence<T>
where
    T: Copy + FromPrimitive + Add<Output = T> + Mul<Output = T> + Zero,
{
    /// Returns the sum of the first `n` elements.
    ///
    /// Returns zero when `n` is zero.
    #[must_use]
    pub fn sum(&self, n: usize) -> T {
        if n == 0 {
            return T::zero();
        }

        let half = n / 2;

        if n.is_multiple_of(2) {
            T::from_usize(half).unwrap() * (self.first + self.nth(n - 1))
        } else {
            T::from_usize(n).unwrap() * self.nth(half)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Element access

    #[test]
    fn first_element() {
        let sequence = ArithmeticSequence::new(2_i64, 3);

        assert_eq!(sequence.nth(0), 2);
    }

    #[test]
    fn increasing_sequence() {
        let sequence = ArithmeticSequence::new(2_i64, 3);

        assert_eq!(sequence.nth(0), 2);
        assert_eq!(sequence.nth(1), 5);
        assert_eq!(sequence.nth(2), 8);
        assert_eq!(sequence.nth(3), 11);
        assert_eq!(sequence.nth(4), 14);
    }

    #[test]
    fn decreasing_sequence() {
        let sequence = ArithmeticSequence::new(5_i64, -2);

        assert_eq!(sequence.nth(0), 5);
        assert_eq!(sequence.nth(1), 3);
        assert_eq!(sequence.nth(2), 1);
        assert_eq!(sequence.nth(3), -1);
        assert_eq!(sequence.nth(4), -3);
    }

    #[test]
    fn constant_sequence() {
        let sequence = ArithmeticSequence::new(7_i64, 0);

        assert_eq!(sequence.nth(0), 7);
        assert_eq!(sequence.nth(1), 7);
        assert_eq!(sequence.nth(100), 7);
    }

    #[test]
    fn negative_first_element() {
        let sequence = ArithmeticSequence::new(-5_i64, 2);

        assert_eq!(sequence.nth(0), -5);
        assert_eq!(sequence.nth(1), -3);
        assert_eq!(sequence.nth(2), -1);
        assert_eq!(sequence.nth(3), 1);
    }

    #[test]
    fn zero_first_element() {
        let sequence = ArithmeticSequence::new(0_i64, 3);

        assert_eq!(sequence.nth(0), 0);
        assert_eq!(sequence.nth(1), 3);
        assert_eq!(sequence.nth(2), 6);
    }

    #[test]
    fn zero_sequence() {
        let sequence = ArithmeticSequence::new(0_i64, 0);

        assert_eq!(sequence.nth(0), 0);
        assert_eq!(sequence.nth(100), 0);
    }

    #[test]
    fn large_index() {
        let sequence = ArithmeticSequence::new(2_i64, 3);

        assert_eq!(sequence.nth(1_000_000), 3_000_002);
    }

    // Partial sums

    #[test]
    fn sum_of_zero_elements() {
        let sequence = ArithmeticSequence::new(2_i64, 3);

        assert_eq!(sequence.sum(0), 0);
    }

    #[test]
    fn sum_of_single_element() {
        let sequence = ArithmeticSequence::new(2_i64, 3);

        assert_eq!(sequence.sum(1), 2);
    }

    #[test]
    fn sum_of_two_elements() {
        let sequence = ArithmeticSequence::new(2_i64, 3);

        assert_eq!(sequence.sum(2), 7);
    }

    #[test]
    fn sum_of_odd_number_of_elements() {
        let sequence = ArithmeticSequence::new(2_i64, 3);

        assert_eq!(sequence.sum(3), 15);
        assert_eq!(sequence.sum(5), 40);
    }

    #[test]
    fn sum_of_even_number_of_elements() {
        let sequence = ArithmeticSequence::new(2_i64, 3);

        assert_eq!(sequence.sum(4), 26);
        assert_eq!(sequence.sum(6), 57);
    }

    #[test]
    fn sum_of_decreasing_sequence() {
        let sequence = ArithmeticSequence::new(5_i64, -2);

        assert_eq!(sequence.sum(5), 5);
        assert_eq!(sequence.sum(6), 0);
        assert_eq!(sequence.sum(7), -7);
    }

    #[test]
    fn sum_of_negative_sequence() {
        let sequence = ArithmeticSequence::new(-2_i64, -3);

        assert_eq!(sequence.sum(5), -40);
        assert_eq!(sequence.sum(6), -57);
    }

    #[test]
    fn sum_of_constant_sequence() {
        let sequence = ArithmeticSequence::new(7_i64, 0);

        assert_eq!(sequence.sum(5), 35);
        assert_eq!(sequence.sum(6), 42);
    }

    #[test]
    fn sum_of_zero_sequence() {
        let sequence = ArithmeticSequence::new(0_i64, 0);

        assert_eq!(sequence.sum(100), 0);
    }

    #[test]
    fn sum_of_large_sequence() {
        let sequence = ArithmeticSequence::new(1_i64, 1);

        assert_eq!(sequence.sum(1_000_000), 500_000_500_000);
    }

    // Iterator

    #[test]
    fn iterator_starts_at_zero_index() {
        let sequence = ArithmeticSequence::new(2_i64, 3);

        assert_eq!(sequence.iter().next(), Some(sequence.nth(0)));
    }

    #[test]
    fn iterate_increasing_sequence() {
        let sequence = ArithmeticSequence::new(2_i64, 3);

        assert_eq!(
            sequence.iter().take(5).collect::<Vec<_>>(),
            vec![2, 5, 8, 11, 14]
        );
    }

    #[test]
    fn iterate_decreasing_sequence() {
        let sequence = ArithmeticSequence::new(5_i64, -2);

        assert_eq!(
            sequence.iter().take(5).collect::<Vec<_>>(),
            vec![5, 3, 1, -1, -3]
        );
    }

    #[test]
    fn iterate_constant_sequence() {
        let sequence = ArithmeticSequence::new(7_i64, 0);

        assert_eq!(sequence.iter().take(5).collect::<Vec<_>>(), vec![7; 5]);
    }

    #[test]
    fn iterator_skip() {
        let sequence = ArithmeticSequence::new(2_i64, 3);

        assert_eq!(
            sequence.iter().skip(3).take(3).collect::<Vec<_>>(),
            vec![11, 14, 17]
        );
    }

    #[test]
    fn independent_iterators() {
        let sequence = ArithmeticSequence::new(2_i64, 3);

        let mut first = sequence.iter();
        let mut second = sequence.iter();

        assert_eq!(first.next(), Some(2));
        assert_eq!(first.next(), Some(5));
        assert_eq!(second.next(), Some(2));
    }

    // Numeric types

    #[test]
    fn supports_unsigned_integers() {
        let sequence = ArithmeticSequence::new(2_u64, 3);

        assert_eq!(sequence.nth(4), 14);
        assert_eq!(sequence.sum(5), 40);
        assert_eq!(sequence.sum(6), 57);
    }

    #[test]
    fn supports_signed_integers() {
        let sequence = ArithmeticSequence::new(-2_i32, -3);

        assert_eq!(sequence.nth(4), -14);
        assert_eq!(sequence.sum(5), -40);
    }

    #[test]
    fn supports_f32() {
        let sequence = ArithmeticSequence::new(0.5_f32, 0.5);

        assert_eq!(sequence.nth(4), 2.5);
        assert_eq!(sequence.sum(5), 7.5);
        assert_eq!(sequence.sum(6), 10.5);
    }

    #[test]
    fn supports_f64() {
        let sequence = ArithmeticSequence::new(1.5_f64, -0.5);

        assert_eq!(sequence.nth(4), -0.5);
        assert_eq!(sequence.sum(5), 2.5);
        assert_eq!(sequence.sum(6), 1.5);
    }

    // Mathematical properties

    #[test]
    fn difference_between_consecutive_elements_is_constant() {
        let sequence = ArithmeticSequence::new(2_i64, 3);

        for n in 0..100 {
            assert_eq!(sequence.nth(n + 1) - sequence.nth(n), 3);
        }
    }

    #[test]
    fn sum_matches_iterative_sum() {
        for first in -5_i64..=5 {
            for difference in -5_i64..=5 {
                let sequence = ArithmeticSequence::new(first, difference);

                for n in 0..100 {
                    assert_eq!(
                        sequence.sum(n),
                        sequence.iter().take(n).sum::<i64>(),
                        "first={first}, difference={difference}, n={n}"
                    );
                }
            }
        }
    }

    #[test]
    fn consecutive_sums_differ_by_next_element() {
        let sequence = ArithmeticSequence::new(2_i64, 3);

        for n in 0..100 {
            assert_eq!(sequence.sum(n + 1) - sequence.sum(n), sequence.nth(n));
        }
    }

    #[test]
    fn element_matches_iterator_nth() {
        let sequence = ArithmeticSequence::new(2_i64, 3);

        for n in 0..100 {
            assert_eq!(sequence.iter().nth(n), Some(sequence.nth(n)));
        }
    }

    #[test]
    fn sum_of_natural_numbers() {
        let sequence = ArithmeticSequence::new(1_u64, 1);

        assert_eq!(sequence.sum(0), 0);
        assert_eq!(sequence.sum(1), 1);
        assert_eq!(sequence.sum(2), 3);
        assert_eq!(sequence.sum(3), 6);
        assert_eq!(sequence.sum(4), 10);
        assert_eq!(sequence.sum(5), 15);
        assert_eq!(sequence.sum(10), 55);
    }
}
