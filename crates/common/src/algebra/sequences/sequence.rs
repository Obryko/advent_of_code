/// A mathematical sequence with zero-based indexing.
pub trait Sequence {
    type Item;

    /// Returns the element at the given zero-based index.
    ///
    /// Index `0` corresponds to the first element.
    fn nth(&self, n: usize) -> Self::Item;

    /// Returns an iterator starting from the first element
    /// of the sequence, at index `0`.
    fn iter(&self) -> impl Iterator<Item = Self::Item> {
        (0..).map(|n| self.nth(n))
    }
}
