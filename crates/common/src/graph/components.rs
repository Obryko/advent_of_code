use std::collections::HashSet;
use std::hash::Hash;

/// Finds connected components of an undirected graph.
///
/// `nodes` should contain all vertices, including isolated ones.
pub fn connected_components<N, F, I>(
    nodes: impl IntoIterator<Item = N>,
    mut neighbors: F,
) -> Vec<Vec<N>>
where
    N: Eq + Hash + Clone,
    F: FnMut(&N) -> I,
    I: IntoIterator<Item = N>,
{
    let mut visited = HashSet::new();
    let mut components = Vec::new();

    for start in nodes {
        if !visited.insert(start.clone()) {
            continue;
        }

        let mut component = Vec::new();
        let mut stack = vec![start];

        while let Some(node) = stack.pop() {
            for neighbor in neighbors(&node) {
                if visited.insert(neighbor.clone()) {
                    stack.push(neighbor);
                }
            }

            component.push(node);
        }

        components.push(component);
    }

    components
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn should_find_connected_components() {
        let components = connected_components(0..6, |node| match *node {
            0 => vec![1],
            1 => vec![0, 2],
            2 => vec![1],
            3 => vec![4],
            4 => vec![3],
            _ => vec![],
        });

        let mut sizes: Vec<_> = components.iter().map(Vec::len).collect();

        sizes.sort_unstable();

        assert_eq!(sizes, vec![1, 2, 3]);
    }
}
