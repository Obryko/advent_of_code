use super::Worklist;
use std::collections::{HashSet, VecDeque};
use std::hash::Hash;

#[derive(Debug, Clone)]
pub struct HashWorklist<T> {
    queue: VecDeque<T>,
    pending: HashSet<T>,
}

impl<T> HashWorklist<T> {
    pub fn new() -> Self {
        Self {
            queue: VecDeque::new(),
            pending: HashSet::new(),
        }
    }
}

impl<T> Default for HashWorklist<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone + Eq + Hash> Worklist<T> for HashWorklist<T> {
    fn push_front(&mut self, item: T) -> bool {
        if !self.pending.insert(item.clone()) {
            return false;
        }

        self.queue.push_front(item);
        true
    }

    fn push_back(&mut self, item: T) -> bool {
        if !self.pending.insert(item.clone()) {
            return false;
        }

        self.queue.push_back(item);
        true
    }

    fn pop_front(&mut self) -> Option<T> {
        let item = self.queue.pop_front()?;
        self.pending.remove(&item);
        Some(item)
    }

    fn contains(&self, item: &T) -> bool {
        self.pending.contains(item)
    }

    fn len(&self) -> usize {
        self.queue.len()
    }
}

impl<T: Clone + Eq + Hash> FromIterator<T> for HashWorklist<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut worklist = Self::new();
        worklist.extend(iter);
        worklist
    }
}
