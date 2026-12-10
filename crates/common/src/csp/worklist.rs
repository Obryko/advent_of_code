use std::collections::{HashSet, VecDeque};
use std::hash::Hash;

pub struct Worklist<T> {
    queue: VecDeque<T>,
    pending: HashSet<T>,
}
impl<T> Worklist<T> {
    pub fn new() -> Self {
        Self {
            queue: VecDeque::new(),
            pending: HashSet::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.queue.len()
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }
}

impl<T: Eq + Hash> Worklist<T> {
    pub fn contains(&self, item: &T) -> bool {
        self.pending.contains(item)
    }

    pub fn pop_front(&mut self) -> Option<T> {
        let item = self.queue.pop_front()?;
        self.pending.remove(&item);
        Some(item)
    }
}

impl<T: Clone + Eq + Hash> Worklist<T> {
    pub fn push_front(&mut self, item: T) -> bool {
        if !self.pending.insert(item.clone()) {
            return false;
        }

        self.queue.push_front(item);
        true
    }

    pub fn push_back(&mut self, item: T) -> bool {
        if !self.pending.insert(item.clone()) {
            return false;
        }

        self.queue.push_back(item);
        true
    }
}

impl<T> Default for Worklist<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone + Eq + Hash> FromIterator<T> for Worklist<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut worklist = Self::new();

        for item in iter {
            worklist.push_back(item);
        }

        worklist
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_prevent_duplicates() {
        let mut worklist = Worklist::new();

        assert!(worklist.push_back(1));
        assert!(!worklist.push_back(1));
        assert!(!worklist.push_front(1));
        assert_eq!(worklist.len(), 1);
    }

    #[test]
    fn should_allow_reinsertion_after_pop() {
        let mut worklist = Worklist::new();

        worklist.push_back(1);

        assert_eq!(worklist.pop_front(), Some(1));
        assert!(!worklist.contains(&1));
        assert!(worklist.push_back(1));
    }

    #[test]
    fn should_preserve_queue_order() {
        let mut worklist = Worklist::new();

        worklist.push_back(2);
        worklist.push_back(3);
        worklist.push_front(1);

        assert_eq!(worklist.pop_front(), Some(1));
        assert_eq!(worklist.pop_front(), Some(2));
        assert_eq!(worklist.pop_front(), Some(3));
        assert_eq!(worklist.pop_front(), None);
        assert!(worklist.is_empty());
    }

    #[test]
    fn should_collect_unique_items() {
        let worklist: Worklist<_> = [1, 2, 1, 3, 2].into_iter().collect();

        assert_eq!(worklist.len(), 3);
    }
}
