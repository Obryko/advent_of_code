#[cfg(test)]
mod tests;

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};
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

pub fn bfs_reachable<N, F, I>(start: &N, mut neighbors: F) -> HashSet<N>
where
    N: Eq + Hash + Clone,
    F: FnMut(&N) -> I,
    I: IntoIterator<Item = N>,
{
    let mut visited = HashSet::from([start.clone()]);
    let mut queue = VecDeque::from([start.clone()]);

    while let Some(current) = queue.pop_front() {
        for neighbor in neighbors(&current) {
            if visited.insert(neighbor.clone()) {
                queue.push_back(neighbor);
            }
        }
    }

    visited
}

pub fn bfs_shortest_path<N, F, I>(start: &N, goal: &N, mut neighbors: F) -> Option<Vec<N>>
where
    N: Eq + Hash + Clone,
    F: FnMut(&N) -> I,
    I: IntoIterator<Item = N>,
{
    let mut queue = VecDeque::from([start.clone()]);

    let mut parents: HashMap<N, Option<N>> = HashMap::from([(start.clone(), None)]);

    while let Some(current) = queue.pop_front() {
        if &current == goal {
            let mut path = vec![current.clone()];
            let mut current = current;

            while let Some(parent) = parents.get(&current).and_then(Option::as_ref) {
                current = parent.clone();
                path.push(current.clone());
            }

            path.reverse();

            return Some(path);
        }

        for neighbor in neighbors(&current) {
            if let Entry::Vacant(entry) = parents.entry(neighbor.clone()) {
                entry.insert(Some(current.clone()));
                queue.push_back(neighbor);
            }
        }
    }

    None
}

pub fn bfs_indexed<F, I>(node_count: usize, start: usize, mut neighbors: F) -> Vec<Option<usize>>
where
    F: FnMut(usize) -> I,
    I: IntoIterator<Item = usize>,
{
    assert!(start < node_count);

    let mut distances = vec![None; node_count];
    let mut queue = VecDeque::from([start]);

    distances[start] = Some(0usize);

    while let Some(current) = queue.pop_front() {
        let distance = distances[current].unwrap() + 1;

        for neighbor in neighbors(current) {
            if distances[neighbor].is_none() {
                distances[neighbor] = Some(distance);
                queue.push_back(neighbor);
            }
        }
    }

    distances
}

pub fn bfs<N, F, I>(start: &N, neighbors: F) -> HashMap<N, usize>
where
    N: Eq + Hash + Clone,
    F: FnMut(&N) -> I,
    I: IntoIterator<Item = N>,
{
    multi_source_bfs([start.clone()], neighbors)
}
