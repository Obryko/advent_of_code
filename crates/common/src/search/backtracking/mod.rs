mod eager;
mod lazy;
mod stats;

pub use eager::{backtrack, backtrack_all, backtrack_with_stats};

pub use lazy::{backtrack_decisions, visit_decisions};

pub use stats::{SearchLimits, SearchStats, SearchStop};

pub enum SearchStep<S> {
    Reject,
    Solved,
    Branch(Vec<S>),
}

#[cfg(test)]
mod tests;
