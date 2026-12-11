use super::{Graph, GraphKind};
use std::collections::HashSet;

// ========================================
// Constructors
// ========================================

#[test]
fn should_create_empty_directed_graph() {
    let graph = Graph::<u32>::directed();

    assert_eq!(graph.kind, GraphKind::Directed);
    assert!(graph.is_empty());
    assert_eq!(graph.node_count(), 0);
    assert_eq!(graph.edge_count(), 0);
}

#[test]
fn should_create_empty_undirected_graph() {
    let graph = Graph::<u32>::undirected();

    assert_eq!(graph.kind, GraphKind::Undirected);
    assert!(graph.is_empty());
    assert_eq!(graph.node_count(), 0);
    assert_eq!(graph.edge_count(), 0);
}

#[test]
fn should_create_graph_with_given_kind() {
    for kind in [GraphKind::Directed, GraphKind::Undirected] {
        let graph = Graph::<u32>::new(kind);

        assert_eq!(graph.kind, kind);
        assert!(graph.is_empty());
    }
}

// ========================================
// Nodes
// ========================================

#[test]
fn should_add_node() {
    let mut graph = Graph::undirected();

    graph.add_node(1);

    assert!(graph.contains_node(&1));
    assert_eq!(graph.node_count(), 1);
    assert_eq!(graph.edge_count(), 0);
    assert!(!graph.is_empty());
}

#[test]
fn should_add_multiple_nodes() {
    let mut graph = Graph::undirected();

    graph.add_node(1);
    graph.add_node(2);
    graph.add_node(3);

    assert_eq!(graph.node_count(), 3);
    assert_eq!(graph.edge_count(), 0);
}

#[test]
fn should_not_add_duplicate_nodes() {
    let mut graph = Graph::undirected();

    graph.add_node(1);
    graph.add_node(1);
    graph.add_node(1);

    assert_eq!(graph.node_count(), 1);
}

#[test]
fn should_preserve_connections_when_adding_existing_node() {
    let mut graph = Graph::undirected();

    graph.add_edge(1, 2);
    graph.add_node(1);

    assert!(graph.contains_edge(&1, &2));
    assert!(graph.contains_edge(&2, &1));
    assert_eq!(graph.node_count(), 2);
    assert_eq!(graph.edge_count(), 1);
}

#[test]
fn should_not_contain_missing_node() {
    let graph = Graph::<u32>::undirected();

    assert!(!graph.contains_node(&1));
}

#[test]
fn should_iterate_over_all_nodes() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);
    graph.add_node(3);

    let nodes: HashSet<_> = graph.nodes().copied().collect();

    assert_eq!(nodes, HashSet::from([1, 2, 3]));
}

#[test]
fn should_return_empty_node_iterator() {
    let graph = Graph::<u32>::undirected();

    assert_eq!(graph.nodes().count(), 0);
}

// ========================================
// Edges
// ========================================

#[test]
fn should_add_directed_edge() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);

    assert!(graph.contains_edge(&1, &2));
    assert!(!graph.contains_edge(&2, &1));
    assert_eq!(graph.node_count(), 2);
    assert_eq!(graph.edge_count(), 1);
}

#[test]
fn should_add_undirected_edge() {
    let mut graph = Graph::undirected();

    graph.add_edge(1, 2);

    assert!(graph.contains_edge(&1, &2));
    assert!(graph.contains_edge(&2, &1));
    assert_eq!(graph.node_count(), 2);
    assert_eq!(graph.edge_count(), 1);
}

#[test]
fn should_create_missing_nodes_when_adding_edge() {
    for kind in [GraphKind::Directed, GraphKind::Undirected] {
        let mut graph = Graph::new(kind);

        graph.add_edge(1, 2);

        assert!(graph.contains_node(&1));
        assert!(graph.contains_node(&2));
    }
}

#[test]
fn should_add_edge_between_existing_nodes() {
    let mut graph = Graph::undirected();

    graph.add_node(1);
    graph.add_node(2);
    graph.add_edge(1, 2);

    assert_eq!(graph.node_count(), 2);
    assert_eq!(graph.edge_count(), 1);
    assert!(graph.contains_edge(&1, &2));
}

#[test]
fn should_not_add_duplicate_directed_edges() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);
    graph.add_edge(1, 2);

    assert_eq!(graph.edge_count(), 1);
}

#[test]
fn should_not_add_duplicate_undirected_edges() {
    let mut graph = Graph::undirected();

    graph.add_edge(1, 2);
    graph.add_edge(2, 1);
    graph.add_edge(1, 2);

    assert_eq!(graph.edge_count(), 1);
}

#[test]
fn should_count_opposite_directed_edges_separately() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);
    graph.add_edge(2, 1);

    assert_eq!(graph.edge_count(), 2);
    assert!(graph.contains_edge(&1, &2));
    assert!(graph.contains_edge(&2, &1));
}

#[test]
fn should_not_contain_missing_edge() {
    let mut graph = Graph::directed();

    graph.add_node(1);
    graph.add_node(2);

    assert!(!graph.contains_edge(&1, &2));
    assert!(!graph.contains_edge(&2, &1));
    assert!(!graph.contains_edge(&1, &3));
    assert!(!graph.contains_edge(&3, &1));
}

#[test]
fn should_not_allow_self_loops() {
    for kind in [GraphKind::Directed, GraphKind::Undirected] {
        let mut graph = Graph::new(kind);

        graph.add_node(1);
        graph.add_edge(1, 1);
        graph.add_edge(2, 2);

        assert!(!graph.contains_edge(&1, &1));
        assert!(!graph.contains_node(&2));
        assert_eq!(graph.node_count(), 1);
        assert_eq!(graph.edge_count(), 0);
        assert_eq!(graph.degree(&1), Some(0));
    }
}

// ========================================
// Edge count
// ========================================

#[test]
fn should_count_directed_edges() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);
    graph.add_edge(1, 3);
    graph.add_edge(2, 3);
    graph.add_edge(3, 1);

    assert_eq!(graph.edge_count(), 4);
}

#[test]
fn should_count_undirected_edges_only_once() {
    let mut graph = Graph::undirected();

    graph.add_edge(1, 2);
    graph.add_edge(1, 3);
    graph.add_edge(2, 3);

    assert_eq!(graph.edge_count(), 3);
}

// ========================================
// Neighbors
// ========================================

#[test]
fn should_return_outgoing_neighbors() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);
    graph.add_edge(1, 3);
    graph.add_edge(4, 1);

    let neighbors: HashSet<_> = graph.out_neighbors(&1).copied().collect();

    assert_eq!(neighbors, HashSet::from([2, 3]));
}

#[test]
fn should_return_incoming_neighbors() {
    let mut graph = Graph::directed();

    graph.add_edge(2, 1);
    graph.add_edge(3, 1);
    graph.add_edge(1, 4);

    let neighbors: HashSet<_> = graph.in_neighbors(&1).copied().collect();

    assert_eq!(neighbors, HashSet::from([2, 3]));
}

#[test]
fn should_return_only_predecessors() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 3);
    graph.add_edge(1, 4);
    graph.add_edge(2, 3);
    graph.add_edge(2, 5);

    let neighbors: HashSet<_> = graph.in_neighbors(&3).copied().collect();

    assert_eq!(neighbors, HashSet::from([1, 2]));
}

#[test]
fn should_return_all_neighbors_for_directed_graph() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);
    graph.add_edge(1, 3);
    graph.add_edge(4, 1);

    let neighbors: HashSet<_> = graph.neighbors(&1).copied().collect();

    assert_eq!(neighbors, HashSet::from([2, 3, 4]));
}

#[test]
fn should_not_return_duplicate_neighbors() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);
    graph.add_edge(2, 1);
    graph.add_edge(3, 1);
    graph.add_edge(1, 4);

    let neighbors: Vec<_> = graph.neighbors(&1).copied().collect();

    assert_eq!(neighbors.len(), 3);
    assert_eq!(
        neighbors.into_iter().collect::<HashSet<_>>(),
        HashSet::from([2, 3, 4])
    );
}

#[test]
fn should_return_equal_neighbors_for_undirected_graph() {
    let mut graph = Graph::undirected();

    graph.add_edge(1, 2);
    graph.add_edge(3, 1);

    let expected = HashSet::from([2, 3]);

    let all: HashSet<_> = graph.neighbors(&1).copied().collect();
    let incoming: HashSet<_> = graph.in_neighbors(&1).copied().collect();
    let outgoing: HashSet<_> = graph.out_neighbors(&1).copied().collect();

    assert_eq!(all, expected);
    assert_eq!(incoming, expected);
    assert_eq!(outgoing, expected);

    assert_eq!(graph.neighbors(&1).count(), 2);
}

#[test]
fn should_return_no_neighbors_for_isolated_node() {
    let mut graph = Graph::directed();

    graph.add_node(1);

    assert_eq!(graph.neighbors(&1).count(), 0);
    assert_eq!(graph.in_neighbors(&1).count(), 0);
    assert_eq!(graph.out_neighbors(&1).count(), 0);
}

#[test]
fn should_return_no_neighbors_for_missing_node() {
    for kind in [GraphKind::Directed, GraphKind::Undirected] {
        let mut graph = Graph::new(kind);

        graph.add_edge(1, 2);

        assert_eq!(graph.neighbors(&3).count(), 0);
        assert_eq!(graph.in_neighbors(&3).count(), 0);
        assert_eq!(graph.out_neighbors(&3).count(), 0);
    }
}

#[test]
fn should_return_no_outgoing_neighbors_for_sink() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);

    assert_eq!(graph.out_neighbors(&2).count(), 0);
    assert_eq!(graph.in_neighbors(&2).count(), 1);
}

#[test]
fn should_return_no_incoming_neighbors_for_source() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);

    assert_eq!(graph.in_neighbors(&1).count(), 0);
    assert_eq!(graph.out_neighbors(&1).count(), 1);
}

// ========================================
// Degree
// ========================================

#[test]
fn should_return_degree_for_undirected_node() {
    let mut graph = Graph::undirected();

    graph.add_edge(1, 2);
    graph.add_edge(1, 3);
    graph.add_edge(1, 4);

    assert_eq!(graph.degree(&1), Some(3));
    assert_eq!(graph.degree(&2), Some(1));
    assert_eq!(graph.degree(&3), Some(1));
    assert_eq!(graph.degree(&4), Some(1));
}

#[test]
fn should_return_total_degree_for_directed_node() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);
    graph.add_edge(1, 3);
    graph.add_edge(4, 1);

    assert_eq!(graph.degree(&1), Some(3));
    assert_eq!(graph.in_degree(&1), Some(1));
    assert_eq!(graph.out_degree(&1), Some(2));
}

#[test]
fn should_return_in_degree_for_directed_node() {
    let mut graph = Graph::directed();

    graph.add_edge(2, 1);
    graph.add_edge(3, 1);
    graph.add_edge(1, 4);

    assert_eq!(graph.in_degree(&1), Some(2));
    assert_eq!(graph.in_degree(&2), Some(0));
    assert_eq!(graph.in_degree(&4), Some(1));
}

#[test]
fn should_return_out_degree_for_directed_node() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);
    graph.add_edge(1, 3);
    graph.add_edge(4, 1);

    assert_eq!(graph.out_degree(&1), Some(2));
    assert_eq!(graph.out_degree(&2), Some(0));
    assert_eq!(graph.out_degree(&4), Some(1));
}

#[test]
fn should_return_equal_degrees_for_undirected_node() {
    let mut graph = Graph::undirected();

    graph.add_edge(1, 2);
    graph.add_edge(1, 3);

    assert_eq!(graph.degree(&1), Some(2));
    assert_eq!(graph.in_degree(&1), Some(2));
    assert_eq!(graph.out_degree(&1), Some(2));
}

#[test]
fn should_return_zero_for_isolated_node_degrees() {
    for kind in [GraphKind::Directed, GraphKind::Undirected] {
        let mut graph = Graph::new(kind);

        graph.add_node(1);

        assert_eq!(graph.degree(&1), Some(0));
        assert_eq!(graph.in_degree(&1), Some(0));
        assert_eq!(graph.out_degree(&1), Some(0));
    }
}

#[test]
fn should_return_none_for_missing_node_degrees() {
    for kind in [GraphKind::Directed, GraphKind::Undirected] {
        let graph = Graph::<u32>::new(kind);

        assert_eq!(graph.degree(&1), None);
        assert_eq!(graph.in_degree(&1), None);
        assert_eq!(graph.out_degree(&1), None);
    }
}

#[test]
fn should_return_correct_degrees_for_source_and_sink() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);

    assert_eq!(graph.in_degree(&1), Some(0));
    assert_eq!(graph.out_degree(&1), Some(1));
    assert_eq!(graph.degree(&1), Some(1));

    assert_eq!(graph.in_degree(&2), Some(1));
    assert_eq!(graph.out_degree(&2), Some(0));
    assert_eq!(graph.degree(&2), Some(1));
}

#[test]
fn should_count_opposite_edges_in_total_degree() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);
    graph.add_edge(2, 1);

    assert_eq!(graph.degree(&1), Some(2));
    assert_eq!(graph.neighbors(&1).count(), 1);
}

// ========================================
// Remove edges
// ========================================

#[test]
fn should_remove_directed_edge() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);

    assert!(graph.remove_edge(&1, &2));
    assert!(!graph.contains_edge(&1, &2));
    assert_eq!(graph.edge_count(), 0);
    assert_eq!(graph.node_count(), 2);
}

#[test]
fn should_remove_undirected_edge_in_both_directions() {
    let mut graph = Graph::undirected();

    graph.add_edge(1, 2);

    assert!(graph.remove_edge(&1, &2));

    assert!(!graph.contains_edge(&1, &2));
    assert!(!graph.contains_edge(&2, &1));
    assert_eq!(graph.edge_count(), 0);
    assert_eq!(graph.node_count(), 2);
}

#[test]
fn should_remove_undirected_edge_in_reverse_order() {
    let mut graph = Graph::undirected();

    graph.add_edge(1, 2);

    assert!(graph.remove_edge(&2, &1));

    assert!(!graph.contains_edge(&1, &2));
    assert!(!graph.contains_edge(&2, &1));
}

#[test]
fn should_preserve_opposite_directed_edge() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);
    graph.add_edge(2, 1);

    assert!(graph.remove_edge(&1, &2));

    assert!(!graph.contains_edge(&1, &2));
    assert!(graph.contains_edge(&2, &1));
    assert_eq!(graph.edge_count(), 1);
}

#[test]
fn should_return_false_when_removing_missing_edge() {
    for kind in [GraphKind::Directed, GraphKind::Undirected] {
        let mut graph = Graph::new(kind);

        graph.add_edge(1, 2);
        graph.add_node(3);

        let before = graph.adjacency.clone();

        assert!(!graph.remove_edge(&1, &3));
        assert!(!graph.remove_edge(&1, &4));
        assert!(!graph.remove_edge(&4, &1));
        assert!(!graph.remove_edge(&4, &5));

        assert_eq!(graph.adjacency, before);
    }
}

#[test]
fn should_return_false_when_removing_self_loop() {
    for kind in [GraphKind::Directed, GraphKind::Undirected] {
        let mut graph = Graph::new(kind);

        graph.add_edge(1, 2);

        let before = graph.adjacency.clone();

        assert!(!graph.remove_edge(&1, &1));
        assert_eq!(graph.adjacency, before);
    }
}

#[test]
fn should_return_false_when_removing_edge_twice() {
    let mut graph = Graph::undirected();

    graph.add_edge(1, 2);

    assert!(graph.remove_edge(&1, &2));
    assert!(!graph.remove_edge(&1, &2));
    assert_eq!(graph.node_count(), 2);
    assert_eq!(graph.edge_count(), 0);
}

#[test]
fn should_update_degrees_after_removing_edge() {
    let mut graph = Graph::undirected();

    graph.add_edge(1, 2);
    graph.add_edge(1, 3);

    assert!(graph.remove_edge(&1, &2));

    assert_eq!(graph.degree(&1), Some(1));
    assert_eq!(graph.degree(&2), Some(0));
    assert_eq!(graph.degree(&3), Some(1));
}

#[test]
fn should_update_directed_degrees_after_removing_edge() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);
    graph.add_edge(2, 1);

    assert!(graph.remove_edge(&1, &2));

    assert_eq!(graph.in_degree(&1), Some(1));
    assert_eq!(graph.out_degree(&1), Some(0));

    assert_eq!(graph.in_degree(&2), Some(0));
    assert_eq!(graph.out_degree(&2), Some(1));
}

// ========================================
// Remove nodes
// ========================================

#[test]
fn should_remove_isolated_node() {
    let mut graph = Graph::undirected();

    graph.add_node(1);

    assert!(graph.remove_node(&1));
    assert!(!graph.contains_node(&1));
    assert!(graph.is_empty());
    assert_eq!(graph.node_count(), 0);
}

#[test]
fn should_remove_node_with_all_undirected_edges() {
    let mut graph = Graph::undirected();

    graph.add_edge(1, 2);
    graph.add_edge(1, 3);
    graph.add_edge(2, 3);

    assert!(graph.remove_node(&1));

    assert!(!graph.contains_node(&1));
    assert!(!graph.contains_edge(&2, &1));
    assert!(!graph.contains_edge(&3, &1));

    assert!(graph.contains_edge(&2, &3));
    assert!(graph.contains_edge(&3, &2));

    assert_eq!(graph.node_count(), 2);
    assert_eq!(graph.edge_count(), 1);
}

#[test]
fn should_remove_node_with_incoming_and_outgoing_edges() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);
    graph.add_edge(2, 1);
    graph.add_edge(3, 1);
    graph.add_edge(2, 3);

    assert!(graph.remove_node(&1));

    assert!(!graph.contains_node(&1));
    assert!(!graph.contains_edge(&1, &2));
    assert!(!graph.contains_edge(&2, &1));
    assert!(!graph.contains_edge(&3, &1));

    assert!(graph.contains_edge(&2, &3));

    assert_eq!(graph.node_count(), 2);
    assert_eq!(graph.edge_count(), 1);
}

#[test]
fn should_remove_node_even_with_unrelated_nodes() {
    for kind in [GraphKind::Directed, GraphKind::Undirected] {
        let mut graph = Graph::new(kind);

        graph.add_edge(2, 1);
        graph.add_edge(3, 1);
        graph.add_edge(4, 1);
        graph.add_edge(1, 5);
        graph.add_edge(6, 7);
        graph.add_node(8);

        assert!(graph.remove_node(&1));

        assert!(!graph.contains_node(&1));
        assert_eq!(graph.node_count(), 7);
        assert_eq!(graph.edge_count(), 1);

        for node in graph.nodes() {
            assert!(!graph.contains_edge(node, &1));
        }

        assert!(graph.contains_edge(&6, &7));
    }
}

#[test]
fn should_preserve_isolated_neighbors_after_removing_node() {
    let mut graph = Graph::undirected();

    graph.add_edge(1, 2);
    graph.add_edge(1, 3);

    assert!(graph.remove_node(&1));

    assert!(graph.contains_node(&2));
    assert!(graph.contains_node(&3));
    assert_eq!(graph.node_count(), 2);
    assert_eq!(graph.edge_count(), 0);
    assert!(!graph.is_empty());
}

#[test]
fn should_not_modify_graph_when_removing_missing_node() {
    for kind in [GraphKind::Directed, GraphKind::Undirected] {
        let mut graph = Graph::new(kind);

        graph.add_edge(1, 2);

        let before = graph.adjacency.clone();

        assert!(!graph.remove_node(&3));
        assert_eq!(graph.adjacency, before);
    }
}

#[test]
fn should_return_false_when_removing_node_twice() {
    let mut graph = Graph::undirected();

    graph.add_node(1);

    assert!(graph.remove_node(&1));
    assert!(!graph.remove_node(&1));
}

#[test]
fn should_allow_readding_removed_node() {
    let mut graph = Graph::undirected();

    graph.add_edge(1, 2);

    assert!(graph.remove_node(&1));

    graph.add_node(1);

    assert!(graph.contains_node(&1));
    assert_eq!(graph.degree(&1), Some(0));
    assert_eq!(graph.edge_count(), 0);
}

#[test]
fn should_remove_all_nodes_and_edges() {
    let mut graph = Graph::undirected();

    graph.add_edge(1, 2);
    graph.add_edge(2, 3);

    assert!(graph.remove_node(&1));
    assert!(graph.remove_node(&2));
    assert!(graph.remove_node(&3));

    assert!(graph.is_empty());
    assert_eq!(graph.node_count(), 0);
    assert_eq!(graph.edge_count(), 0);
}

// ========================================
// Graph invariants
// ========================================

#[test]
fn should_satisfy_handshaking_lemma() {
    let mut graph = Graph::undirected();

    graph.add_edge(1, 2);
    graph.add_edge(2, 3);
    graph.add_edge(3, 4);
    graph.add_edge(4, 1);
    graph.add_edge(1, 3);
    graph.add_node(5);

    let total_degree: usize = graph.nodes().filter_map(|node| graph.degree(node)).sum();

    assert_eq!(total_degree, 2 * graph.edge_count());
}

#[test]
fn should_have_equal_total_in_and_out_degrees() {
    let mut graph = Graph::directed();

    graph.add_edge(1, 2);
    graph.add_edge(1, 3);
    graph.add_edge(2, 3);
    graph.add_edge(3, 1);

    let total_in_degree: usize = graph.nodes().filter_map(|node| graph.in_degree(node)).sum();

    let total_out_degree: usize = graph
        .nodes()
        .filter_map(|node| graph.out_degree(node))
        .sum();

    assert_eq!(total_in_degree, graph.edge_count());
    assert_eq!(total_out_degree, graph.edge_count());
}

#[test]
fn should_preserve_undirected_symmetry_after_mutations() {
    let mut graph = Graph::undirected();

    graph.add_edge(1, 2);
    graph.add_edge(2, 3);
    graph.add_edge(3, 4);
    graph.add_edge(4, 1);
    graph.add_edge(2, 4);

    assert!(graph.remove_edge(&2, &3));
    assert!(graph.remove_node(&1));

    for node in graph.nodes() {
        for neighbor in graph.out_neighbors(node) {
            assert!(graph.contains_node(neighbor));
            assert!(graph.contains_edge(neighbor, node));
        }
    }
}

#[test]
fn should_not_contain_dangling_edges_after_mutations() {
    for kind in [GraphKind::Directed, GraphKind::Undirected] {
        let mut graph = Graph::new(kind);

        graph.add_edge(1, 2);
        graph.add_edge(2, 3);
        graph.add_edge(3, 1);
        graph.add_edge(4, 2);

        assert!(graph.remove_node(&2));

        for node in graph.nodes() {
            for neighbor in graph.out_neighbors(node) {
                assert!(graph.contains_node(neighbor));
            }
        }
    }
}

// ========================================
// Generic types
// ========================================

#[test]
fn should_support_string_nodes() {
    let mut graph = Graph::directed();

    let from = String::from("service-a");
    let to = String::from("service-b");

    graph.add_edge(from.clone(), to.clone());

    assert!(graph.contains_node(&from));
    assert!(graph.contains_node(&to));
    assert!(graph.contains_edge(&from, &to));

    assert_eq!(graph.node_count(), 2);
    assert_eq!(graph.edge_count(), 1);

    assert!(graph.remove_node(&from));
    assert!(!graph.contains_node(&from));
    assert!(graph.contains_node(&to));
}

#[test]
fn should_support_tuple_nodes() {
    let mut graph = Graph::undirected();

    graph.add_edge((0, 0), (1, 0));
    graph.add_edge((0, 0), (0, 1));

    assert_eq!(graph.node_count(), 3);
    assert_eq!(graph.edge_count(), 2);
    assert_eq!(graph.degree(&(0, 0)), Some(2));
}

#[test]
fn should_clone_graph_independently() {
    let mut original = Graph::undirected();

    original.add_edge(1, 2);

    let mut cloned = original.clone();

    cloned.add_edge(2, 3);
    assert!(cloned.remove_edge(&1, &2));

    assert_eq!(original.node_count(), 2);
    assert_eq!(original.edge_count(), 1);

    assert_eq!(cloned.node_count(), 3);
    assert_eq!(cloned.edge_count(), 1);

    assert!(original.contains_edge(&1, &2));
    assert!(!cloned.contains_edge(&1, &2));
}

#[test]
fn directed_chain_should_be_weakly_connected() {
    let mut graph = Graph::directed();

    graph.add_edge(0, 1);
    graph.add_edge(1, 2);

    assert!(graph.is_weakly_connected());
    assert!(!graph.is_strongly_connected());
}

#[test]
fn directed_cycle_should_be_strongly_connected() {
    let mut graph = Graph::directed();

    graph.add_edge(0, 1);
    graph.add_edge(1, 2);
    graph.add_edge(2, 0);

    assert!(graph.is_strongly_connected());
}

#[test]
fn isolated_vertex_should_break_connectivity() {
    let mut graph = Graph::directed();

    graph.add_edge(0, 1);
    graph.add_edge(1, 0);
    graph.add_node(2);

    assert!(!graph.is_weakly_connected());
    assert!(!graph.is_strongly_connected());
}
