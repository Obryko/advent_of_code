use super::Worklist;
use std::collections::VecDeque;

#[derive(Debug, Clone)]
pub struct IndexedWorklist {
    queue: VecDeque<usize>,
    pending: Vec<bool>,
}

impl IndexedWorklist {
    pub fn new(size: usize) -> Self {
        Self {
            queue: VecDeque::new(),
            pending: vec![false; size],
        }
    }

    fn mark_pending(&mut self, item: usize) -> bool {
        if self.pending[item] {
            return false;
        }

        self.pending[item] = true;
        true
    }
}

impl Worklist<usize> for IndexedWorklist {
    fn push_front(&mut self, item: usize) -> bool {
        if !self.mark_pending(item) {
            return false;
        }

        self.queue.push_front(item);
        true
    }

    fn push_back(&mut self, item: usize) -> bool {
        if !self.mark_pending(item) {
            return false;
        }

        self.queue.push_back(item);
        true
    }

    fn pop_front(&mut self) -> Option<usize> {
        let item = self.queue.pop_front()?;
        self.pending[item] = false;
        Some(item)
    }

    fn contains(&self, item: &usize) -> bool {
        self.pending.get(*item).copied().unwrap_or(false)
    }

    fn len(&self) -> usize {
        self.queue.len()
    }
}
