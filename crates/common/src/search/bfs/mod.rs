#[cfg(test)]
mod tests;

use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};
use std::hash::Hash;

pub fn multi_source_bfs<N, F, I, S>(starts: S, mut neighbors: F) -> HashMap<N, usize>
where
    N: Eq + Hash + Clone,
    F: FnMut(&N) -> I,
    I: IntoIterator<Item = N>,
    S: IntoIterator<Item = N>,
{
    let mut queue = VecDeque::new();
    let mut visited = HashMap::new();

    for start in starts {
        if let Entry::Vacant(entry) = visited.entry(start.clone()) {
            entry.insert(0usize);
            queue.push_back(start);
        }
    }
    while let Some(current) = queue.pop_front() {
        let Some(distance) = visited.get(&current).copied().map(|n| n + 1) else {
            continue;
        };

        for neighbor in neighbors(&current) {
            if let Entry::Vacant(entry) = visited.entry(neighbor.clone()) {
                entry.insert(distance);
                queue.push_back(neighbor);
            }
        }
    }

    visited
}

pub fn bfs<N, F, I>(start: &N, neighbors: F) -> HashMap<N, usize>
where
    N: Eq + Hash + Clone,
    F: FnMut(&N) -> I,
    I: IntoIterator<Item = N>,
{
    multi_source_bfs([start.clone()], neighbors)
}
