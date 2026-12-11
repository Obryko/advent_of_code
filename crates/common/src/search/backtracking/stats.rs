#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SearchStats {
    pub visited: usize,
    pub rejected: usize,
    pub branches: usize,
    pub solutions: usize,
    pub max_depth: usize,
}

impl SearchStats {
    pub(crate) fn visit(&mut self, depth: usize) {
        self.visited += 1;
        self.max_depth = self.max_depth.max(depth);
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SearchLimits {
    pub max_visited: Option<usize>,
    pub max_depth: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchStop {
    Exhausted,
    StoppedByVisitor,
    VisitLimit,
    DepthLimit,
}
