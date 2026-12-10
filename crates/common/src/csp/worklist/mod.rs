mod grid;
mod hash;
mod indexed;

pub use grid::GridWorklist;
pub use hash::HashWorklist;
pub use indexed::IndexedWorklist;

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
