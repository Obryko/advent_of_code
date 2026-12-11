use super::*;
use crate::graph::Graph;
use std::collections::HashMap;

// ========================================
// Basic traversal
// ========================================

#[test]
fn should_return_start_node_with_zero_distance() {
    let distances = bfs(&1, |_| Vec::<i32>::new());

    assert_eq!(distances, HashMap::from([(1, 0)]));
}

#[test]
fn should_traverse_linear_graph() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);
    graph.add_edge(2, 3);
    graph.add_edge(3, 4);

    let distances = bfs(&1, |node| {
        graph.out_neighbors(node).copied().collect::<Vec<_>>()
    });

    assert_eq!(distances, HashMap::from([(1, 0), (2, 1), (3, 2), (4, 3),]));
}

#[test]
fn should_traverse_branching_graph() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);
    graph.add_edge(1, 3);
    graph.add_edge(2, 4);
    graph.add_edge(2, 5);
    graph.add_edge(3, 6);

    let distances = bfs(&1, |node| {
        graph.out_neighbors(node).copied().collect::<Vec<_>>()
    });

    assert_eq!(
        distances,
        HashMap::from([(1, 0), (2, 1), (3, 1), (4, 2), (5, 2), (6, 2),])
    );
}

#[test]
fn should_traverse_undirected_graph() {
    let mut graph = Graph::undirected();

    graph.add_edge(1, 2);
    graph.add_edge(2, 3);
    graph.add_edge(3, 4);

    let distances = bfs(&3, |node| {
        graph.out_neighbors(node).copied().collect::<Vec<_>>()
    });

    assert_eq!(distances, HashMap::from([(1, 2), (2, 1), (3, 0), (4, 1),]));
}

// ========================================
// Directed traversal
// ========================================

#[test]
fn should_respect_edge_direction() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);
    graph.add_edge(2, 3);

    let distances = bfs(&2, |node| {
        graph.out_neighbors(node).copied().collect::<Vec<_>>()
    });

    assert_eq!(distances, HashMap::from([(2, 0), (3, 1),]));

    assert!(!distances.contains_key(&1));
}

#[test]
fn should_not_traverse_from_sink_node() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);

    let distances = bfs(&2, |node| {
        graph.out_neighbors(node).copied().collect::<Vec<_>>()
    });

    assert_eq!(distances, HashMap::from([(2, 0)]));
}

#[test]
fn should_support_reverse_traversal() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);
    graph.add_edge(2, 3);

    let distances = bfs(&3, |node| {
        graph.in_neighbors(node).copied().collect::<Vec<_>>()
    });

    assert_eq!(distances, HashMap::from([(1, 2), (2, 1), (3, 0),]));
}

// ========================================
// Cycles
// ========================================

#[test]
fn should_handle_directed_cycle() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);
    graph.add_edge(2, 3);
    graph.add_edge(3, 1);

    let distances = bfs(&1, |node| {
        graph.out_neighbors(node).copied().collect::<Vec<_>>()
    });

    assert_eq!(distances, HashMap::from([(1, 0), (2, 1), (3, 2),]));
}

#[test]
fn should_handle_undirected_cycle() {
    let mut graph = Graph::undirected();

    graph.add_edge(1, 2);
    graph.add_edge(2, 3);
    graph.add_edge(3, 1);

    let distances = bfs(&1, |node| {
        graph.out_neighbors(node).copied().collect::<Vec<_>>()
    });

    assert_eq!(distances, HashMap::from([(1, 0), (2, 1), (3, 1),]));
}

#[test]
fn should_handle_self_loops_in_neighbor_provider() {
    let distances = bfs(&1, |_| [1]);

    assert_eq!(distances, HashMap::from([(1, 0)]));
}

#[test]
fn should_handle_duplicate_neighbors() {
    let distances = bfs(&1, |node| match node {
        1 => vec![2, 2, 2, 3, 3],
        _ => vec![],
    });

    assert_eq!(distances, HashMap::from([(1, 0), (2, 1), (3, 1),]));
}

// ========================================
// Shortest paths
// ========================================

#[test]
fn should_find_shortest_distance() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);
    graph.add_edge(1, 3);
    graph.add_edge(3, 4);
    graph.add_edge(4, 2);

    let distances = bfs(&1, |node| {
        graph.out_neighbors(node).copied().collect::<Vec<_>>()
    });

    assert_eq!(distances, HashMap::from([(1, 0), (2, 1), (3, 1), (4, 2),]));
}

#[test]
fn should_handle_multiple_paths_to_same_node() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);
    graph.add_edge(1, 3);
    graph.add_edge(2, 4);
    graph.add_edge(3, 4);

    let distances = bfs(&1, |node| {
        graph.out_neighbors(node).copied().collect::<Vec<_>>()
    });

    assert_eq!(distances, HashMap::from([(1, 0), (2, 1), (3, 1), (4, 2),]));
}

#[test]
fn should_not_overwrite_shortest_distance() {
    let distances = bfs(&1, |node| match node {
        1 => vec![2, 3],
        2 | 3 => vec![4],
        4 => vec![5],
        5 => vec![2],
        _ => vec![],
    });

    assert_eq!(distances.get(&1), Some(&0));
    assert_eq!(distances.get(&2), Some(&1));
    assert_eq!(distances.get(&3), Some(&1));
    assert_eq!(distances.get(&4), Some(&2));
    assert_eq!(distances.get(&5), Some(&3));
}

#[test]
fn should_return_same_distances_regardless_of_neighbor_order() {
    let first = bfs(&1, |node| match node {
        1 => vec![2, 3],
        2 => vec![4, 5],
        3 => vec![5, 6],
        _ => vec![],
    });

    let second = bfs(&1, |node| match node {
        1 => vec![3, 2],
        2 => vec![5, 4],
        3 => vec![6, 5],
        _ => vec![],
    });

    assert_eq!(first, second);
}

// ========================================
// Disconnected graphs
// ========================================

#[test]
fn should_ignore_unreachable_nodes() {
    let mut graph = Graph::undirected();

    graph.add_edge(1, 2);
    graph.add_edge(2, 3);
    graph.add_edge(4, 5);
    graph.add_node(6);

    let distances = bfs(&1, |node| {
        graph.out_neighbors(node).copied().collect::<Vec<_>>()
    });

    assert_eq!(distances, HashMap::from([(1, 0), (2, 1), (3, 2),]));

    assert!(!distances.contains_key(&4));
    assert!(!distances.contains_key(&5));
    assert!(!distances.contains_key(&6));
}

#[test]
fn should_handle_isolated_node() {
    let mut graph = Graph::undirected();

    graph.add_edge(1, 2);
    graph.add_node(3);

    let distances = bfs(&3, |node| {
        graph.out_neighbors(node).copied().collect::<Vec<_>>()
    });

    assert_eq!(distances, HashMap::from([(3, 0)]));
}

// ========================================
// Algorithm invariants
// ========================================

#[test]
fn should_process_each_node_exactly_once() {
    let mut calls = HashMap::<i32, usize>::new();

    let distances = bfs(&1, |node| {
        *calls.entry(*node).or_default() += 1;

        match node {
            1 => vec![2, 3],
            2 | 3 => vec![4],
            4 => vec![1, 2, 3],
            _ => vec![],
        }
    });

    assert_eq!(calls.len(), distances.len());

    assert_eq!(calls, HashMap::from([(1, 1), (2, 1), (3, 1), (4, 1),]));
}

#[test]
fn should_process_nodes_in_non_decreasing_distance_order() {
    let mut order = Vec::new();

    let distances = bfs(&1, |node| {
        order.push(*node);

        match node {
            1 => vec![2, 3],
            2 => vec![4, 5],
            3 => vec![6],
            4 => vec![7],
            _ => vec![],
        }
    });

    let processed_distances: Vec<_> = order.iter().map(|node| distances[node]).collect();

    assert!(
        processed_distances
            .windows(2)
            .all(|pair| pair[0] <= pair[1])
    );
}

#[test]
fn should_not_process_unreachable_nodes() {
    let mut graph = Graph::directed();
    let mut calls = Vec::new();

    graph.add_edge(1, 2);
    graph.add_edge(3, 4);

    bfs(&1, |node| {
        calls.push(*node);

        graph.out_neighbors(node).copied().collect::<Vec<_>>()
    });

    assert_eq!(calls, vec![1, 2]);
}

// ========================================
// Generic node types
// ========================================

#[test]
fn should_support_string_nodes() {
    let mut graph = Graph::directed();

    graph.add_edge(String::from("gateway"), String::from("service"));

    graph.add_edge(String::from("service"), String::from("database"));

    let distances = bfs(&String::from("gateway"), |node| {
        graph.out_neighbors(node).cloned().collect::<Vec<_>>()
    });

    assert_eq!(distances.get("gateway"), Some(&0));
    assert_eq!(distances.get("service"), Some(&1));
    assert_eq!(distances.get("database"), Some(&2));
}

#[test]
fn should_support_tuple_nodes() {
    let distances = bfs(&(0, 0), |&(x, y)| {
        let mut neighbors = Vec::new();

        if x < 2 {
            neighbors.push((x + 1, y));
        }

        if y < 2 {
            neighbors.push((x, y + 1));
        }

        neighbors
    });

    assert_eq!(distances.len(), 9);
    assert_eq!(distances.get(&(0, 0)), Some(&0));
    assert_eq!(distances.get(&(1, 1)), Some(&2));
    assert_eq!(distances.get(&(2, 2)), Some(&4));
}

// ========================================
// Implicit graphs
// ========================================

#[test]
fn should_traverse_implicit_linear_graph() {
    let distances = bfs(&0, |&node| (node < 10).then_some(node + 1));

    assert_eq!(distances.len(), 11);

    for node in 0..=10 {
        assert_eq!(distances.get(&node), Some(&(node as usize)));
    }
}

#[test]
fn should_accept_array_as_neighbor_provider() {
    let distances = bfs(&false, |node| [!*node]);

    assert_eq!(distances, HashMap::from([(false, 0), (true, 1),]));
}

#[test]
fn should_accept_iterator_as_neighbor_provider() {
    let distances = bfs(&0usize, |&node| {
        (node + 1..=node + 2).filter(|&next| next <= 4)
    });

    assert_eq!(
        distances,
        HashMap::from([(0, 0), (1, 1), (2, 1), (3, 2), (4, 2),])
    );
}

#[test]
fn should_traverse_implicit_graph_with_obstacles() {
    let distances = bfs(&(0i32, 0i32), |&(x, y)| {
        [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
            .into_iter()
            .filter(|&(nx, ny)| {
                (0..3).contains(&nx)
                    && (0..3).contains(&ny)
                    && (nx, ny) != (1, 0)
                    && (nx, ny) != (1, 1)
            })
    });

    assert_eq!(distances.len(), 7);

    assert_eq!(distances.get(&(0, 0)), Some(&0));
    assert_eq!(distances.get(&(2, 0)), Some(&6));

    assert!(!distances.contains_key(&(1, 0)));
    assert!(!distances.contains_key(&(1, 1)));
}

#[test]
fn should_return_empty_distances_without_sources() {
    let distances = multi_source_bfs(Vec::<i32>::new(), |_| Vec::<i32>::new());

    assert!(distances.is_empty());
}

#[test]
fn should_initialize_all_sources_with_zero_distance() {
    let distances = multi_source_bfs([1, 2, 3], |_| Vec::<i32>::new());

    assert_eq!(distances, HashMap::from([(1, 0), (2, 0), (3, 0)]));
}

#[test]
fn should_find_distance_from_nearest_source() {
    let distances = multi_source_bfs([1, 7], |&node| match node {
        1 => vec![2],
        7 => vec![6],
        n => vec![n - 1, n + 1],
    });

    assert_eq!(
        distances,
        HashMap::from([(1, 0), (2, 1), (3, 2), (4, 3), (5, 2), (6, 1), (7, 0),])
    );
}

#[test]
fn should_process_duplicate_sources_only_once() {
    let mut calls = HashMap::new();

    let distances = multi_source_bfs([1, 2, 1, 3, 2], |&node| {
        *calls.entry(node).or_insert(0) += 1;
        Vec::<i32>::new()
    });

    assert_eq!(distances, HashMap::from([(1, 0), (2, 0), (3, 0)]));

    assert_eq!(calls, HashMap::from([(1, 1), (2, 1), (3, 1)]));
}

#[test]
fn should_not_overwrite_source_distances() {
    let distances = multi_source_bfs([1, 2], |node| match node {
        1 => vec![2, 3],
        2 => vec![1, 4],
        _ => vec![],
    });

    assert_eq!(distances, HashMap::from([(1, 0), (2, 0), (3, 1), (4, 1),]));
}

#[test]
fn should_traverse_disconnected_components() {
    let distances = multi_source_bfs([1, 4], |node| match node {
        1 => vec![2],
        2 => vec![3],
        4 => vec![5],
        5 => vec![6],
        _ => vec![],
    });

    assert_eq!(
        distances,
        HashMap::from([(1, 0), (2, 1), (3, 2), (4, 0), (5, 1), (6, 2),])
    );
}

#[test]
fn should_return_same_distances_regardless_of_source_order() {
    let neighbors = |&node: &i32| match node {
        1 => vec![2],
        5 => vec![4],
        n => vec![n - 1, n + 1],
    };

    let first = multi_source_bfs([1, 5], neighbors);
    let second = multi_source_bfs([5, 1], neighbors);

    assert_eq!(first, second);
}

#[test]
fn should_produce_same_result_as_single_source_bfs() {
    let neighbors = |&node: &i32| (node < 10).then_some(node + 1);

    let single = bfs(&0, neighbors);
    let multi = multi_source_bfs([0], neighbors);

    assert_eq!(single, multi);
}

fn test_neighbors(node: &usize) -> Vec<usize> {
    match node {
        0 => vec![1, 2],
        1 => vec![0, 3],
        2 => vec![0, 4],
        3 => vec![1],
        4 => vec![2],
        _ => vec![],
    }
}

#[test]
fn should_find_reachable_nodes() {
    assert_eq!(
        bfs_reachable(&0, test_neighbors),
        HashSet::from([0, 1, 2, 3, 4])
    );
}

#[test]
fn should_find_shortest_path() {
    assert_eq!(
        bfs_shortest_path(&0, &4, test_neighbors),
        Some(vec![0, 2, 4])
    );
}

#[test]
fn should_return_path_to_start() {
    assert_eq!(bfs_shortest_path(&0, &0, test_neighbors), Some(vec![0]));
}

#[test]
fn should_return_none_for_unreachable_goal() {
    assert_eq!(bfs_shortest_path(&0, &5, test_neighbors), None);
}

#[test]
fn indexed_bfs_should_calculate_distances() {
    assert_eq!(
        bfs_indexed(6, 0, |node| test_neighbors(&node)),
        vec![Some(0), Some(1), Some(1), Some(2), Some(2), None,]
    );
}
