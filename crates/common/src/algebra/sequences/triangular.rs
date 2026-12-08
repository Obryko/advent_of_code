use crate::algebra::sequences::Sequence;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TriangularSequence;

impl Sequence for TriangularSequence {
    type Item = u64;

    fn nth(&self, n: usize) -> Self::Item {
        let n = n as u64;
        if n.is_multiple_of(2) {
            (n / 2) * (n + 1)
        } else {
            n * n.div_ceil(2)
        }
    }
}
impl TriangularSequence {
    fn discriminant(value: u64) -> u128 {
        1 + 8 * u128::from(value)
    }

    pub fn floor_index(&self, value: u64) -> usize {
        let delta = Self::discriminant(value);

        usize::try_from((delta.isqrt() - 1) / 2).expect("Triangular index exceeds usize")
    }

    pub fn ceil_index(&self, value: u64) -> usize {
        let n = self.floor_index(value);

        n + usize::from(self.nth(n) != value)
    }

    pub fn contains(&self, value: u64) -> bool {
        let delta = Self::discriminant(value);
        let root = delta.isqrt();

        root * root == delta
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Element access

    #[test]
    fn zero_element() {
        assert_eq!(TriangularSequence.nth(0), 0);
    }

    #[test]
    fn first_elements() {
        let sequence = TriangularSequence;
        let expected = [0, 1, 3, 6, 10, 15, 21, 28, 36, 45, 55];

        for (n, value) in expected.into_iter().enumerate() {
            assert_eq!(sequence.nth(n), value);
        }
    }

    #[test]
    fn even_index() {
        assert_eq!(TriangularSequence.nth(100), 5050);
    }

    #[test]
    fn odd_index() {
        assert_eq!(TriangularSequence.nth(101), 5151);
    }

    #[test]
    fn large_index() {
        assert_eq!(TriangularSequence.nth(1_000_000), 500_000_500_000);
    }

    // Iterator

    #[test]
    fn iterate_sequence() {
        assert_eq!(
            TriangularSequence.iter().take(10).collect::<Vec<_>>(),
            vec![0, 1, 3, 6, 10, 15, 21, 28, 36, 45]
        );
    }

    #[test]
    fn iterator_skip() {
        assert_eq!(
            TriangularSequence
                .iter()
                .skip(5)
                .take(3)
                .collect::<Vec<_>>(),
            vec![15, 21, 28]
        );
    }

    // Discriminant

    #[test]
    fn zero_discriminant_input() {
        assert_eq!(TriangularSequence::discriminant(0), 1);
    }

    #[test]
    fn discriminant_of_triangular_number() {
        assert_eq!(TriangularSequence::discriminant(15), 121);
    }

    #[test]
    fn discriminant_of_non_triangular_number() {
        assert_eq!(TriangularSequence::discriminant(17), 137);
    }

    #[test]
    fn discriminant_of_maximum_value() {
        assert_eq!(
            TriangularSequence::discriminant(u64::MAX),
            147_573_952_589_676_412_921_u128
        );
    }

    // Floor index

    #[test]
    fn floor_index_of_zero() {
        assert_eq!(TriangularSequence.floor_index(0), 0);
    }

    #[test]
    fn floor_index_of_exact_value() {
        let sequence = TriangularSequence;

        assert_eq!(sequence.floor_index(1), 1);
        assert_eq!(sequence.floor_index(3), 2);
        assert_eq!(sequence.floor_index(6), 3);
        assert_eq!(sequence.floor_index(10), 4);
        assert_eq!(sequence.floor_index(15), 5);
    }

    #[test]
    fn floor_index_between_elements() {
        let sequence = TriangularSequence;

        assert_eq!(sequence.floor_index(2), 1);
        assert_eq!(sequence.floor_index(4), 2);
        assert_eq!(sequence.floor_index(5), 2);
        assert_eq!(sequence.floor_index(14), 4);
        assert_eq!(sequence.floor_index(17), 5);
        assert_eq!(sequence.floor_index(20), 5);
    }

    // Ceil index

    #[test]
    fn ceil_index_of_zero() {
        assert_eq!(TriangularSequence.ceil_index(0), 0);
    }

    #[test]
    fn ceil_index_of_exact_value() {
        let sequence = TriangularSequence;

        assert_eq!(sequence.ceil_index(1), 1);
        assert_eq!(sequence.ceil_index(3), 2);
        assert_eq!(sequence.ceil_index(6), 3);
        assert_eq!(sequence.ceil_index(10), 4);
        assert_eq!(sequence.ceil_index(15), 5);
    }

    #[test]
    fn ceil_index_between_elements() {
        let sequence = TriangularSequence;

        assert_eq!(sequence.ceil_index(2), 2);
        assert_eq!(sequence.ceil_index(4), 3);
        assert_eq!(sequence.ceil_index(5), 3);
        assert_eq!(sequence.ceil_index(14), 5);
        assert_eq!(sequence.ceil_index(17), 6);
        assert_eq!(sequence.ceil_index(20), 6);
    }

    // Membership

    #[test]
    fn contains_zero() {
        assert!(TriangularSequence.contains(0));
    }

    #[test]
    fn contains_triangular_numbers() {
        let sequence = TriangularSequence;

        for value in [1, 3, 6, 10, 15, 21, 28, 36, 45, 55] {
            assert!(sequence.contains(value));
        }
    }

    #[test]
    fn rejects_non_triangular_numbers() {
        let sequence = TriangularSequence;

        for value in [2, 4, 5, 7, 8, 9, 11, 12, 13, 14] {
            assert!(!sequence.contains(value));
        }
    }

    // Mathematical properties

    #[test]
    fn difference_between_consecutive_elements() {
        let sequence = TriangularSequence;

        for n in 0..10_000 {
            assert_eq!(sequence.nth(n + 1) - sequence.nth(n), (n + 1) as u64);
        }
    }

    #[test]
    fn sequence_is_strictly_increasing() {
        let sequence = TriangularSequence;

        for n in 0..10_000 {
            assert!(sequence.nth(n + 1) > sequence.nth(n));
        }
    }

    #[test]
    fn floor_index_roundtrip() {
        let sequence = TriangularSequence;

        for n in 0..10_000 {
            assert_eq!(sequence.floor_index(sequence.nth(n)), n);
        }
    }

    #[test]
    fn ceil_index_roundtrip() {
        let sequence = TriangularSequence;

        for n in 0..10_000 {
            assert_eq!(sequence.ceil_index(sequence.nth(n)), n);
        }
    }

    #[test]
    fn contains_every_generated_element() {
        let sequence = TriangularSequence;

        for value in sequence.iter().take(10_000) {
            assert!(sequence.contains(value));
        }
    }

    #[test]
    fn floor_index_bounds() {
        let sequence = TriangularSequence;

        for value in 0..10_000 {
            let n = sequence.floor_index(value);

            assert!(sequence.nth(n) <= value);
            assert!(sequence.nth(n + 1) > value);
        }
    }

    #[test]
    fn ceil_index_bounds() {
        let sequence = TriangularSequence;

        for value in 1..10_000 {
            let n = sequence.ceil_index(value);

            assert!(sequence.nth(n) >= value);
            assert!(sequence.nth(n - 1) < value);
        }
    }

    #[test]
    fn floor_and_ceil_relationship() {
        let sequence = TriangularSequence;

        for value in 0..10_000 {
            let floor = sequence.floor_index(value);
            let ceil = sequence.ceil_index(value);

            assert!(ceil == floor || ceil == floor + 1);
            assert_eq!(floor == ceil, sequence.contains(value));
        }
    }

    #[test]
    fn matches_arithmetic_sequence_sum() {
        use crate::algebra::sequences::ArithmeticSequence;

        let triangular = TriangularSequence;
        let arithmetic = ArithmeticSequence::new(1_u64, 1);

        for n in 0..10_000 {
            assert_eq!(triangular.nth(n), arithmetic.sum(n));
        }
    }

    // Numerical precision and overflow boundaries

    #[test]
    fn avoids_intermediate_multiplication_overflow() {
        assert_eq!(TriangularSequence.nth(65_536), 2_147_516_416);
    }

    #[test]
    fn exact_inverse_beyond_f64_integer_precision() {
        let sequence = TriangularSequence;
        let n = 1_usize << 27;
        let value = sequence.nth(n);

        assert!(value > (1_u64 << 53));

        assert_eq!(sequence.floor_index(value), n);
        assert_eq!(sequence.ceil_index(value), n);

        assert_eq!(sequence.floor_index(value - 1), n - 1);
        assert_eq!(sequence.ceil_index(value + 1), n + 1);

        assert!(sequence.contains(value));
        assert!(!sequence.contains(value - 1));
        assert!(!sequence.contains(value + 1));
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn largest_representable_triangular_number() {
        let sequence = TriangularSequence;
        let n = 6_074_000_999_usize;
        let value = 18_446_744_070_963_499_500_u64;

        assert_eq!(sequence.nth(n), value);
        assert_eq!(sequence.floor_index(value), n);
        assert_eq!(sequence.ceil_index(value), n);
        assert!(sequence.contains(value));
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn maximum_u64_floor_index() {
        assert_eq!(TriangularSequence.floor_index(u64::MAX), 6_074_000_999);
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn maximum_u64_ceil_index() {
        assert_eq!(TriangularSequence.ceil_index(u64::MAX), 6_074_001_000);
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn maximum_u64_is_not_triangular() {
        assert!(!TriangularSequence.contains(u64::MAX));
    }
}
