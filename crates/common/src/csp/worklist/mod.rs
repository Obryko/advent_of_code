mod grid;
mod hash;
mod indexed;

pub use grid::GridWorklist;
pub use hash::HashWorklist;
pub use indexed::IndexedWorklist;

/// A deduplicating queue of pending items.
///
/// An item may appear at most once while pending.
/// Once removed, it may be inserted again.
///
/// Implementations must return `false` on duplicate insertion.
/// Indexed implementations may panic on out-of-range insertion.
pub trait Worklist<T> {
    fn push_front(&mut self, item: T) -> bool;
    fn push_back(&mut self, item: T) -> bool;
    fn pop_front(&mut self) -> Option<T>;
    fn contains(&self, item: &T) -> bool;
    fn len(&self) -> usize;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn extend(&mut self, items: impl IntoIterator<Item = T>) {
        for item in items {
            self.push_back(item);
        }
    }
}

#[cfg(test)]
mod tests;
