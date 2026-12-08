use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RealRoots<T = f64> {
    None,
    One(T),
    Two(T, T),
    Infinite,
}

impl<T> RealRoots<T> {
    pub fn is_empty(&self) -> bool {
        matches!(self, Self::None)
    }

    pub fn is_infinite(&self) -> bool {
        matches!(self, Self::Infinite)
    }

    pub fn count(&self) -> Option<usize> {
        match self {
            Self::None => Some(0),
            Self::One(_) => Some(1),
            Self::Two(_, _) => Some(2),
            Self::Infinite => None,
        }
    }
}

impl<T: PartialOrd + Copy> RealRoots<T> {
    pub fn min(&self) -> Option<T> {
        self.min_max(Ordering::Greater)
    }

    pub fn max(&self) -> Option<T> {
        self.min_max(Ordering::Less)
    }

    fn min_max(&self, order: Ordering) -> Option<T> {
        match self {
            Self::One(x) => Some(*x),
            Self::Two(x1, x2) => match x1.partial_cmp(x2)? {
                o if o == order => Some(*x2),
                _ => Some(*x1),
            },
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_roots() {
        let roots = RealRoots::<f64>::None;

        assert!(roots.is_empty());
        assert!(!roots.is_infinite());
        assert_eq!(roots.count(), Some(0));
        assert_eq!(roots.min(), None);
        assert_eq!(roots.max(), None);
    }

    #[test]
    fn infinite_roots() {
        let roots = RealRoots::<f64>::Infinite;

        assert!(!roots.is_empty());
        assert!(roots.is_infinite());
        assert_eq!(roots.count(), None);
        assert_eq!(roots.min(), None);
        assert_eq!(roots.max(), None);
    }

    #[test]
    fn single_root() {
        let roots = RealRoots::One(5.0);

        assert!(!roots.is_empty());
        assert!(!roots.is_infinite());
        assert_eq!(roots.count(), Some(1));
        assert_eq!(roots.min(), Some(5.0));
        assert_eq!(roots.max(), Some(5.0));
    }

    #[test]
    fn two_roots() {
        let roots = RealRoots::Two(2.0, 5.0);

        assert!(!roots.is_empty());
        assert!(!roots.is_infinite());
        assert_eq!(roots.count(), Some(2));
        assert_eq!(roots.min(), Some(2.0));
        assert_eq!(roots.max(), Some(5.0));
    }

    #[test]
    fn unordered_roots() {
        let roots = RealRoots::Two(5.0, 2.0);

        assert_eq!(roots.min(), Some(2.0));
        assert_eq!(roots.max(), Some(5.0));
    }

    #[test]
    fn negative_roots() {
        let roots = RealRoots::Two(-3.0, -7.0);

        assert_eq!(roots.min(), Some(-7.0));
        assert_eq!(roots.max(), Some(-3.0));
    }

    #[test]
    fn equal_roots() {
        let roots = RealRoots::Two(3.0, 3.0);

        assert_eq!(roots.min(), Some(3.0));
        assert_eq!(roots.max(), Some(3.0));
    }

    #[test]
    fn incomparable_roots() {
        for roots in [
            RealRoots::Two(f64::NAN, 1.0),
            RealRoots::Two(1.0, f64::NAN),
            RealRoots::Two(f64::NAN, f64::NAN),
        ] {
            assert_eq!(roots.min(), None);
            assert_eq!(roots.max(), None);
        }
    }

    #[test]
    fn integer_roots() {
        let roots = RealRoots::Two(10_i64, -5_i64);

        assert_eq!(roots.min(), Some(-5));
        assert_eq!(roots.max(), Some(10));
    }

    #[test]
    fn f32_roots() {
        let roots = RealRoots::Two(1.5_f32, 2.5_f32);

        assert_eq!(roots.min(), Some(1.5));
        assert_eq!(roots.max(), Some(2.5));
    }

    #[test]
    fn metadata_without_numeric_bounds() {
        struct Value;

        let roots = RealRoots::One(Value);

        assert!(!roots.is_empty());
        assert!(!roots.is_infinite());
        assert_eq!(roots.count(), Some(1));
    }
}
