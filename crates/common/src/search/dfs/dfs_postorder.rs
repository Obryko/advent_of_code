use std::collections::HashSet;
use std::hash::Hash;

enum Visit<N> {
    Enter(N),
    Exit(N),
}

pub fn dfs_postorder<N, F, I>(start: &N, mut neighbors: F) -> Vec<N>
where
    N: Eq + Hash + Clone,
    F: FnMut(&N) -> I,
    I: IntoIterator<Item = N>,
{
    let mut visited = HashSet::new();
    let mut order = Vec::new();
    let mut stack = vec![Visit::Enter(start.clone())];

    while let Some(visit) = stack.pop() {
        match visit {
            Visit::Enter(node) => {
                if !visited.insert(node.clone()) {
                    continue;
                }

                stack.push(Visit::Exit(node.clone()));
                stack.extend(neighbors(&node).into_iter().map(Visit::Enter));
            }
            Visit::Exit(node) => {
                order.push(node);
            }
        }
    }

    order
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn postorder_single_node() {
        let result = dfs_postorder(&1, |_| []);

        assert_eq!(result, vec![1]);
    }

    #[test]
    fn postorder_linear_graph() {
        let result = dfs_postorder(&1, |node| match node {
            1 => vec![2],
            2 => vec![3],
            3 => vec![4],
            _ => vec![],
        });

        assert_eq!(result, vec![4, 3, 2, 1]);
    }

    #[test]
    fn postorder_tree() {
        let result = dfs_postorder(&1, |node| match node {
            1 => vec![2, 3],
            2 => vec![4, 5],
            3 => vec![6, 7],
            _ => vec![],
        });

        assert_eq!(result, vec![7, 6, 3, 5, 4, 2, 1]);
    }

    #[test]
    fn postorder_shared_dependency() {
        let result = dfs_postorder(&1, |node| match node {
            1 => vec![2, 3],
            2 | 3 => vec![4],
            _ => vec![],
        });

        assert_eq!(result, vec![4, 3, 2, 1]);
    }

    #[test]
    fn postorder_cycle() {
        let result = dfs_postorder(&1, |node| match node {
            1 => vec![2],
            2 => vec![3],
            3 => vec![1],
            _ => vec![],
        });

        assert_eq!(result, vec![3, 2, 1]);
    }

    #[test]
    fn postorder_self_loop() {
        let result = dfs_postorder(&1, |_| [1]);

        assert_eq!(result, vec![1]);
    }

    #[test]
    fn postorder_disconnected_graph() {
        let result = dfs_postorder(&1, |node| match node {
            1 => vec![2],
            3 => vec![4],
            _ => vec![],
        });

        assert_eq!(result, vec![2, 1]);
    }

    #[test]
    fn postorder_duplicate_edges() {
        let result = dfs_postorder(&1, |node| match node {
            1 => vec![2, 2, 2],
            _ => vec![],
        });

        assert_eq!(result, vec![2, 1]);
    }
}
