pub trait SquaredLength {
    type Output;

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
                        x.unsigned_abs() as u128,
                        y.unsigned_abs() as u128,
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
