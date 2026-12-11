/// A finite set of possible values for a CSP variable.
///
/// Implementations must not expose duplicate values.
pub trait Domain {
    type Value;

    /// Returns the number of distinct remaining values.
    fn len(&self) -> usize;

    fn contains(&self, value: Self::Value) -> bool;

    /// Removes a value and returns whether the domain changed.
    fn remove(&mut self, value: Self::Value) -> bool;

    /// Iterates over every remaining value exactly once.
    fn iter(&self) -> impl Iterator<Item = Self::Value>;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn is_resolved(&self) -> bool {
        self.len() == 1
    }

    fn resolved(&self) -> Option<Self::Value> {
        if self.is_resolved() {
            self.iter().next()
        } else {
            None
        }
    }
}
