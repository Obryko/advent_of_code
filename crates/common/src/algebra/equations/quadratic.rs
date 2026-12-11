use crate::algebra::equations::linear::solve_linear;
use crate::algebra::equations::roots::RealRoots;
use num_traits::Float;

#[must_use]
pub fn discriminant<T: Float>(a: T, b: T, c: T) -> T {
    let four = T::from(4).unwrap();

    b.mul_add(b, -(four * a * c))
}

#[must_use]
pub fn solve_quadratic<T: Float>(a: T, b: T, c: T) -> RealRoots<T> {
    assert!(
        a.is_finite() && b.is_finite() && c.is_finite(),
        "Non-finite quadratic coefficients",
    );
    if a.is_zero() {
        return solve_linear(b, c);
    }

    let delta = discriminant(a, b, c);
    let zero = T::zero();
    let two = T::one() + T::one();

    assert!(delta.is_finite(), "Non-finite discriminant");

    match delta {
        d if d < zero => RealRoots::None,
        d if d == zero => RealRoots::One(-(b / two) / a),
        d => {
            let sqrt = d.sqrt();
            let q = -(b / two + sqrt.copysign(b) / two);

            let x1 = q / a;
            let x2 = c / q;

            RealRoots::Two(x1.min(x2), x1.max(x2))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Discriminant

    #[test]
    fn positive_discriminant() {
        assert_eq!(discriminant(1.0_f64, -5.0, 6.0), 1.0);
    }

    #[test]
    fn zero_discriminant() {
        assert_eq!(discriminant(1.0_f64, -4.0, 4.0), 0.0);
    }

    #[test]
    fn negative_discriminant() {
        assert_eq!(discriminant(1.0_f64, 0.0, 1.0), -4.0);
    }

    // Quadratic equations

    #[test]
    fn two_positive_roots() {
        assert_eq!(
            solve_quadratic(1.0_f64, -5.0, 6.0),
            RealRoots::Two(2.0, 3.0)
        );
    }

    #[test]
    fn two_negative_roots() {
        assert_eq!(
            solve_quadratic(1.0_f64, 5.0, 6.0),
            RealRoots::Two(-3.0, -2.0)
        );
    }

    #[test]
    fn opposite_sign_roots() {
        assert_eq!(
            solve_quadratic(1.0_f64, 0.0, -4.0),
            RealRoots::Two(-2.0, 2.0)
        );
    }

    #[test]
    fn double_positive_root() {
        assert_eq!(solve_quadratic(1.0_f64, -4.0, 4.0), RealRoots::One(2.0));
    }

    #[test]
    fn double_negative_root() {
        assert_eq!(solve_quadratic(1.0_f64, 4.0, 4.0), RealRoots::One(-2.0));
    }

    #[test]
    fn double_zero_root() {
        assert_eq!(solve_quadratic(1.0_f64, 0.0, 0.0), RealRoots::One(0.0));
    }

    #[test]
    fn no_real_roots() {
        assert_eq!(solve_quadratic(1.0_f64, 0.0, 1.0), RealRoots::None);
    }

    #[test]
    fn zero_constant() {
        assert_eq!(
            solve_quadratic(1.0_f64, -5.0, 0.0),
            RealRoots::Two(0.0, 5.0)
        );
    }

    #[test]
    fn negative_leading_coefficient() {
        assert_eq!(
            solve_quadratic(-1.0_f64, 5.0, -6.0),
            RealRoots::Two(2.0, 3.0)
        );
    }

    #[test]
    fn non_unit_leading_coefficient() {
        assert_eq!(
            solve_quadratic(2.0_f64, -7.0, 3.0),
            RealRoots::Two(0.5, 3.0)
        );
    }

    // Degenerate equations

    #[test]
    fn degenerates_to_linear() {
        assert_eq!(solve_quadratic(0.0_f64, 2.0, -6.0), RealRoots::One(3.0));
    }

    #[test]
    fn degenerate_without_roots() {
        assert_eq!(solve_quadratic(0.0_f64, 0.0, 5.0), RealRoots::None);
    }

    #[test]
    fn degenerate_with_infinite_roots() {
        assert_eq!(solve_quadratic(0.0_f64, 0.0, 0.0), RealRoots::Infinite);
    }

    // Numerical stability

    fn assert_close(actual: f64, expected: f64) {
        let tolerance = 8.0 * f64::EPSILON * expected.abs();

        assert!(
            (actual - expected).abs() <= tolerance,
            "Expected {expected:e}, got {actual:e}"
        );
    }

    #[test]
    fn catastrophic_cancellation_positive_b() {
        let RealRoots::Two(x1, x2) = solve_quadratic(1.0_f64, 1e16, 1.0) else {
            panic!("Expected two roots");
        };

        assert_close(x1, -1e16);
        assert_close(x2, -1e-16);
    }

    #[test]
    fn catastrophic_cancellation_negative_b() {
        let RealRoots::Two(x1, x2) = solve_quadratic(1.0_f64, -1e16, 1.0) else {
            panic!("Expected two roots");
        };

        assert_close(x1, 1e-16);
        assert_close(x2, 1e16);
    }

    #[test]
    fn small_positive_discriminant() {
        let RealRoots::Two(x1, x2) = solve_quadratic(1.0_f64, 0.0, -1e-20) else {
            panic!("Expected two roots");
        };

        assert_close(x1, -1e-10);
        assert_close(x2, 1e-10);
    }

    #[test]
    fn irrational_roots() {
        let RealRoots::Two(x1, x2) = solve_quadratic(1.0_f64, 0.0, -2.0) else {
            panic!("Expected two roots");
        };

        assert_close(x1, -2.0_f64.sqrt());
        assert_close(x2, 2.0_f64.sqrt());
    }

    #[test]
    fn supports_f32() {
        assert_eq!(
            solve_quadratic(1.0_f32, -5.0, 6.0),
            RealRoots::Two(2.0_f32, 3.0_f32)
        );
    }

    #[test]
    fn catastrophic_cancellation_f32() {
        let RealRoots::Two(x1, x2) = solve_quadratic(1.0_f32, 1e8, 1.0) else {
            panic!("Expected two roots");
        };

        assert_eq!(x1, -1e8);

        let expected = -1e-8_f32;
        let tolerance = 8.0 * f32::EPSILON * expected.abs();

        assert!((x2 - expected).abs() <= tolerance);
    }
}
