use std::collections::HashSet;
use std::hash::Hash;

enum Visit<N> {
    Enter(N),
    Exit(N),
}

pub fn topological_sort<N, F, I>(
    nodes: impl IntoIterator<Item = N>,
    mut neighbors: F,
) -> Option<Vec<N>>
where
    N: Eq + Hash + Clone,
    F: FnMut(&N) -> I,
    I: IntoIterator<Item = N>,
{
    let mut active = HashSet::new();
    let mut completed = HashSet::new();
    let mut order = Vec::new();
    let mut stack = Vec::new();

    for start in nodes {
        stack.push(Visit::Enter(start));

        while let Some(visit) = stack.pop() {
            match visit {
                Visit::Enter(node) => {
                    if completed.contains(&node) {
                        continue;
                    }

                    if !active.insert(node.clone()) {
                        return None;
                    }

                    stack.push(Visit::Exit(node.clone()));

                    stack.extend(neighbors(&node).into_iter().map(Visit::Enter));
                }

                Visit::Exit(node) => {
                    active.remove(&node);
                    completed.insert(node.clone());
                    order.push(node);
                }
            }
        }
    }

    order.reverse();

    Some(order)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn should_sort_dag() {
        let order = topological_sort(0..4, |node| match *node {
            0 => vec![1, 2],
            1 | 2 => vec![3],
            _ => vec![],
        })
        .unwrap();

        let position = |node| order.iter().position(|&n| n == node).unwrap();

        assert!(position(0) < position(1));
        assert!(position(0) < position(2));
        assert!(position(1) < position(3));
        assert!(position(2) < position(3));
    }

    #[test]
    fn should_detect_cycle() {
        assert_eq!(
            topological_sort(0..3, |node| { vec![(*node + 1) % 3] }),
            None
        );
    }

    #[test]
    fn should_detect_self_loop() {
        assert_eq!(topological_sort([0], |node| [*node]), None);
    }
}
