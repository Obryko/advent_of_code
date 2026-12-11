/// Computes the squared Euclidean length of a 2D vector.
///
/// Integer implementations use `u128` as the output type.
/// Floating-point implementations preserve their scalar type.
pub trait SquaredLength {
    type Output;

    /// Computes `x² + y²`.
    ///
    /// # Panics
    ///
    /// Integer implementations panic if the squared length
    /// exceeds the representable range of `u128`.
    ///
    /// Floating-point implementations may return infinity or NaN.
    fn squared_length(x: Self, y: Self) -> Self::Output;
}

fn squared_length_u128(x: u128, y: u128) -> u128 {
    let x = x.checked_mul(x).expect("Squared length overflow");
    let y = y.checked_mul(y).expect("Squared length overflow");

    x.checked_add(y).expect("Squared length overflow")
}
macro_rules! impl_signed_squared_length {
    ($($t:ty),+ $(,)?) => {
        $(
            impl SquaredLength for $t {
                type Output = u128;

                fn squared_length(x: Self, y: Self) -> u128 {
                    squared_length_u128(
                        u128::try_from(x.unsigned_abs()).unwrap(),
                        u128::try_from(y.unsigned_abs()).unwrap(),
                    )
                }
            }
        )+
    };
}

macro_rules! impl_unsigned_squared_length {
    ($($t:ty),+ $(,)?) => {
        $(
            impl SquaredLength for $t {
                type Output = u128;

                fn squared_length(x: Self, y: Self) -> u128 {
                    squared_length_u128(x as u128, y as u128)
                }
            }
        )+
    };
}

impl_signed_squared_length!(i8, i16, i32, i64, i128, isize);
impl_unsigned_squared_length!(u8, u16, u32, u64, u128, usize);

impl SquaredLength for f32 {
    type Output = f32;

    fn squared_length(x: Self, y: Self) -> Self {
        x * x + y * y
    }
}

impl SquaredLength for f64 {
    type Output = f64;

    fn squared_length(x: Self, y: Self) -> Self {
        x * x + y * y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "Squared length overflow")]
    fn should_reject_squared_length_overflow() {
        let _ = u128::squared_length(u128::MAX, 0);
    }
}
