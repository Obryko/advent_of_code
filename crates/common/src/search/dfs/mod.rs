pub mod dfs_postorder;

pub use dfs_postorder as postorder;

use std::collections::HashSet;
use std::hash::Hash;

pub fn dfs<N, F, I>(start: &N, mut neighbors: F) -> HashSet<N>
where
    N: Eq + Hash + Clone,
    F: FnMut(&N) -> I,
    I: IntoIterator<Item = N>,
{
    let mut visited = HashSet::from([start.clone()]);
    let mut stack = vec![start.clone()];

    while let Some(node) = stack.pop() {
        for neighbor in neighbors(&node) {
            if visited.insert(neighbor.clone()) {
                stack.push(neighbor);
            }
        }
    }

    visited
}
