use crate::algebra::equations::roots::RealRoots;
use num_traits::Float;

#[must_use]
pub fn solve_linear<T: Float>(a: T, b: T) -> RealRoots<T> {
    assert!(
        a.is_finite() && b.is_finite(),
        "Non-finite linear coefficients",
    );
    if !a.is_zero() {
        return RealRoots::One(-b / a);
    }

    if b.is_zero() {
        return RealRoots::Infinite;
    }

    RealRoots::None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positive_root() {
        assert_eq!(solve_linear(2.0_f64, -6.0), RealRoots::One(3.0));
    }

    #[test]
    fn negative_root() {
        assert_eq!(solve_linear(2.0_f64, 6.0), RealRoots::One(-3.0));
    }

    #[test]
    fn fractional_root() {
        assert_eq!(solve_linear(2.0_f64, -5.0), RealRoots::One(2.5));
    }

    #[test]
    fn negative_coefficient() {
        assert_eq!(solve_linear(-2.0_f64, 6.0), RealRoots::One(3.0));
    }

    #[test]
    fn zero_root() {
        assert_eq!(solve_linear(5.0_f64, 0.0), RealRoots::One(0.0));
    }

    #[test]
    fn no_roots() {
        assert_eq!(solve_linear(0.0_f64, 5.0), RealRoots::None);
    }

    #[test]
    fn infinite_roots() {
        assert_eq!(solve_linear(0.0_f64, 0.0), RealRoots::Infinite);
    }

    #[test]
    fn negative_zero_coefficient() {
        assert_eq!(solve_linear(-0.0_f64, 5.0), RealRoots::None);
    }

    #[test]
    fn supports_f32() {
        assert_eq!(solve_linear(2.0_f32, -5.0), RealRoots::One(2.5_f32));
    }
}
