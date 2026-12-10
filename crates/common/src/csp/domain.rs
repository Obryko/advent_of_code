pub trait Domain {
    type Value;

    fn len(&self) -> usize;
    fn contains(&self, value: Self::Value) -> bool;
    fn remove(&mut self, value: Self::Value) -> bool;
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
