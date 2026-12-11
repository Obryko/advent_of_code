#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tolerance {
    absolute: f64,
    relative: f64,
}

impl Tolerance {
    pub fn new(absolute: f64, relative: f64) -> Self {
        assert!(absolute.is_finite() && absolute >= 0.0);
        assert!(relative.is_finite() && relative >= 0.0);

        Self { absolute, relative }
    }

    #[must_use]
    pub fn threshold(self, scale: f64) -> f64 {
        self.absolute + self.relative * scale.abs()
    }

    #[must_use]
    pub fn is_zero(self, value: f64, scale: f64) -> bool {
        value.abs() <= self.threshold(scale)
    }
}

impl Default for Tolerance {
    fn default() -> Self {
        Self::new(0.0, 1e-10)
    }
}
