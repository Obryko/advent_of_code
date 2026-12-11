use crate::geometry::grid::Grid;
use crate::geometry::point::Point;
use crate::graph::{Graph, GraphKind};
use crate::search::bfs::bfs;
use std::collections::HashSet;
use std::error::Error;
use std::fmt::Display;
use std::hash::Hash;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GridConversionError {
    EmptyGraph,
    DirectedGraph,
    DisconnectedGraph,
    InvalidDimensions,
    InvalidNodeDegree,
    InvalidCornerCount,
    InvalidTopology,
}

impl Display for GridConversionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GridConversionError::EmptyGraph => write!(f, "Empty graph"),
            GridConversionError::DirectedGraph => write!(f, "Directed graph"),
            GridConversionError::DisconnectedGraph => write!(f, "Disconnected graph"),
            GridConversionError::InvalidDimensions => write!(f, "Invalid dimensions"),
            GridConversionError::InvalidNodeDegree => write!(f, "Invalid node degree"),
            GridConversionError::InvalidCornerCount => write!(f, "Invalid corner count"),
            GridConversionError::InvalidTopology => write!(f, "Invalid topology"),
        }
    }
}

impl Error for GridConversionError {}

impl<N> TryFrom<&Graph<N>> for Grid<N>
where
    N: Eq + Hash + Clone,
{
    type Error = GridConversionError;

    fn try_from(graph: &Graph<N>) -> Result<Self, Self::Error> {
        let layout = validate_grid_shape(graph)?;
        let points = reconstruct_points(graph, &layout)?;
        let grid = build_grid(&layout, &points)?;

        validate_grid_topology(graph, &grid)?;

        Ok(grid)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct GridLayout<'a, N> {
    width: usize,
    height: usize,
    corners: [&'a N; 4],
}

fn validate_grid_shape<N>(graph: &Graph<N>) -> Result<GridLayout<'_, N>, GridConversionError>
where
    N: Eq + Hash + Clone,
{
    if graph.is_empty() {
        return Err(GridConversionError::EmptyGraph);
    }

    if graph.is_kind(GraphKind::Directed) {
        return Err(GridConversionError::DirectedGraph);
    }

    if graph.min_degree() != Some(2) || !matches!(graph.max_degree(), Some(2..=4)) {
        return Err(GridConversionError::InvalidNodeDegree);
    }

    let corners: [&N; 4] = graph
        .nodes_with_degree(2)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| GridConversionError::InvalidCornerCount)?;

    if !graph.is_connected() {
        return Err(GridConversionError::DisconnectedGraph);
    }
    let (width, height) = determine_dimensions(graph.node_count(), graph.edge_count())
        .ok_or(GridConversionError::InvalidDimensions)?;

    Ok(GridLayout {
        corners,
        width,
        height,
    })
}

fn determine_dimensions(nodes: usize, edges: usize) -> Option<(usize, usize)> {
    (2..=nodes.isqrt())
        .filter(|width| nodes % width == 0)
        .map(|width| (width, nodes / width))
        .find(|&(w, h)| ((w - 1) * h).checked_add(w * (h - 1)) == Some(edges))
}

fn reconstruct_points<'a, N>(
    graph: &'a Graph<N>,
    layout: &GridLayout<'a, N>,
) -> Result<Vec<(&'a N, Point)>, GridConversionError>
where
    N: Eq + Hash + Clone,
{
    let origin = layout.corners[0];

    let distances_from_origin = bfs(&origin, |&node| graph.out_neighbors(node));
    let x_axis_corner = layout
        .corners
        .iter()
        .copied()
        .find(|node| distances_from_origin.get(node) == Some(&(layout.width - 1)))
        .ok_or(GridConversionError::InvalidTopology)?;

    let distances_from_x_axis = bfs(&x_axis_corner, |&node| graph.out_neighbors(node));

    graph
        .nodes()
        .map(|node| {
            let origin_dist = distances_from_origin.get(node)?;
            let x_dist = distances_from_x_axis.get(node)?;

            let numerator = origin_dist
                .checked_add(*x_dist)?
                .checked_sub(layout.width - 1)?;

            if !numerator.is_multiple_of(2) {
                return None;
            }

            let y = numerator / 2;
            let x = origin_dist.checked_sub(y)?;

            if x >= layout.width || y >= layout.height {
                return None;
            }

            Some((node, Point::new(x.try_into().ok()?, y.try_into().ok()?)))
        })
        .collect::<Option<Vec<_>>>()
        .ok_or(GridConversionError::InvalidTopology)
}

fn build_grid<N>(
    layout: &GridLayout<'_, N>,
    points: &[(&N, Point)],
) -> Result<Grid<N>, GridConversionError>
where
    N: Clone,
{
    let mut rows = vec![vec![None; layout.width]; layout.height];

    for &(node, point) in points {
        let x = usize::try_from(point.x).map_err(|_| GridConversionError::InvalidTopology)?;

        let y = usize::try_from(point.y).map_err(|_| GridConversionError::InvalidTopology)?;

        let cell = rows
            .get_mut(y)
            .and_then(|row| row.get_mut(x))
            .ok_or(GridConversionError::InvalidTopology)?;

        if cell.is_some() {
            return Err(GridConversionError::InvalidTopology);
        }

        *cell = Some(node.clone());
    }

    let rows = rows
        .into_iter()
        .map(|row| row.into_iter().collect::<Option<Vec<_>>>())
        .collect::<Option<Vec<_>>>()
        .ok_or(GridConversionError::InvalidTopology)?;

    Grid::try_from(rows).map_err(|_| GridConversionError::InvalidTopology)
}

fn validate_grid_topology<N>(graph: &Graph<N>, grid: &Grid<N>) -> Result<(), GridConversionError>
where
    N: Eq + Hash + Clone,
{
    let result = grid.positions().all(|point| {
        let Some(node) = grid.get(point) else {
            return false;
        };
        let grid_neighbors = grid
            .neighbors4(point)
            .filter_map(|neighbor| grid.get(neighbor))
            .collect::<HashSet<_>>();
        let graph_neighbors = graph.out_neighbors(node).collect::<HashSet<_>>();

        grid_neighbors == graph_neighbors
    });

    if !result {
        return Err(GridConversionError::InvalidTopology);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{GridConversionError, determine_dimensions};
    use crate::geometry::grid::Grid;
    use crate::graph::Graph;
    use std::collections::HashSet;
    use std::hash::Hash;

    // ========================================
    // Test helpers
    // ========================================

    fn create_grid_graph(width: usize, height: usize) -> Graph<usize> {
        let mut graph = Graph::undirected();

        for y in 0..height {
            for x in 0..width {
                let node = y * width + x;

                graph.add_node(node);

                if x + 1 < width {
                    graph.add_edge(node, node + 1);
                }

                if y + 1 < height {
                    graph.add_edge(node, node + width);
                }
            }
        }

        graph
    }

    fn assert_grid_matches_graph<N>(graph: &Graph<N>, grid: &Grid<N>)
    where
        N: Eq + Hash + Clone,
    {
        let mut visited = HashSet::new();

        for point in grid.positions() {
            let node = grid.get(point).expect("Grid cell should exist");

            assert!(graph.contains_node(node), "Grid contains an unknown node");

            assert!(visited.insert(node), "Grid contains a duplicated node");

            let grid_neighbors: HashSet<_> = grid
                .neighbors4(point)
                .filter_map(|neighbor| grid.get(neighbor))
                .collect();

            let graph_neighbors: HashSet<_> = graph.out_neighbors(node).collect();

            assert!(
                grid_neighbors == graph_neighbors,
                "Grid and graph neighborhoods differ"
            );
        }

        assert_eq!(visited.len(), graph.node_count());

        assert!(
            graph.nodes().all(|node| visited.contains(node)),
            "Grid is missing graph nodes"
        );
    }

    // ========================================
    // Dimension calculation
    // ========================================

    #[test]
    fn should_determine_dimensions_of_square_grids() {
        let cases = [
            (4, 4, (2, 2)),
            (9, 12, (3, 3)),
            (16, 24, (4, 4)),
            (25, 40, (5, 5)),
            (100, 180, (10, 10)),
        ];

        for (nodes, edges, expected) in cases {
            assert_eq!(determine_dimensions(nodes, edges), Some(expected));
        }
    }

    #[test]
    fn should_determine_dimensions_of_rectangular_grids() {
        let cases = [
            (6, 7, (2, 3)),
            (8, 10, (2, 4)),
            (12, 17, (3, 4)),
            (15, 22, (3, 5)),
            (20, 31, (4, 5)),
            (24, 38, (4, 6)),
            (50, 85, (5, 10)),
        ];

        for (nodes, edges, expected) in cases {
            assert_eq!(determine_dimensions(nodes, edges), Some(expected));
        }
    }

    #[test]
    fn should_reject_invalid_dimensions() {
        let cases = [
            (0, 0),
            (1, 0),
            (2, 1),
            (3, 2),
            (4, 3),
            (4, 5),
            (7, 10),
            (9, 11),
            (9, 13),
            (25, 39),
            (25, 41),
        ];

        for (nodes, edges) in cases {
            assert_eq!(determine_dimensions(nodes, edges), None);
        }
    }

    #[test]
    fn should_reject_one_dimensional_shapes() {
        for nodes in 1..=10 {
            assert_eq!(determine_dimensions(nodes, nodes - 1), None);
        }
    }

    // ========================================
    // Valid square grids
    // ========================================

    #[test]
    fn should_convert_two_by_two_grid() {
        let graph = create_grid_graph(2, 2);

        let grid = Grid::try_from(&graph).expect("Expected a valid 2x2 grid");

        assert_eq!(grid.positions().count(), 4);
        assert_grid_matches_graph(&graph, &grid);
    }

    #[test]
    fn should_convert_three_by_three_grid() {
        let graph = create_grid_graph(3, 3);

        let grid = Grid::try_from(&graph).expect("Expected a valid 3x3 grid");

        assert_eq!(grid.positions().count(), 9);
        assert_grid_matches_graph(&graph, &grid);
    }

    #[test]
    fn should_convert_five_by_five_grid() {
        let graph = create_grid_graph(5, 5);

        let grid = Grid::try_from(&graph).expect("Expected a valid 5x5 grid");

        assert_eq!(grid.positions().count(), 25);
        assert_grid_matches_graph(&graph, &grid);
    }

    #[test]
    fn should_convert_large_square_grid() {
        let graph = create_grid_graph(50, 50);

        let grid = Grid::try_from(&graph).expect("Expected a valid 50x50 grid");

        assert_eq!(grid.positions().count(), 2500);
        assert_grid_matches_graph(&graph, &grid);
    }

    // ========================================
    // Valid rectangular grids
    // ========================================

    #[test]
    fn should_convert_two_by_three_grid() {
        let graph = create_grid_graph(2, 3);

        let grid = Grid::try_from(&graph).expect("Expected a valid 2x3 grid");

        assert_eq!(grid.positions().count(), 6);
        assert_grid_matches_graph(&graph, &grid);
    }

    #[test]
    fn should_convert_three_by_two_grid() {
        let graph = create_grid_graph(3, 2);

        let grid = Grid::try_from(&graph).expect("Expected a valid 3x2 grid");

        assert_eq!(grid.positions().count(), 6);
        assert_grid_matches_graph(&graph, &grid);
    }

    #[test]
    fn should_convert_narrow_grid() {
        let graph = create_grid_graph(2, 20);

        let grid = Grid::try_from(&graph).expect("Expected a valid narrow grid");

        assert_eq!(grid.positions().count(), 40);
        assert_grid_matches_graph(&graph, &grid);
    }

    #[test]
    fn should_convert_rectangular_grid() {
        let graph = create_grid_graph(4, 7);

        let grid = Grid::try_from(&graph).expect("Expected a valid rectangular grid");

        assert_eq!(grid.positions().count(), 28);
        assert_grid_matches_graph(&graph, &grid);
    }

    #[test]
    fn should_convert_multiple_grid_dimensions() {
        for width in 2..=10 {
            for height in 2..=10 {
                let graph = create_grid_graph(width, height);

                let grid = Grid::try_from(&graph).expect("Expected a valid rectangular grid");

                assert_eq!(grid.positions().count(), width * height);

                assert_grid_matches_graph(&graph, &grid);
            }
        }
    }

    // ========================================
    // Generic node types
    // ========================================

    #[test]
    fn should_convert_graph_with_arbitrary_node_ids() {
        let mut graph = Graph::undirected();

        graph.add_edge(100, 500);
        graph.add_edge(500, 300);
        graph.add_edge(300, 900);
        graph.add_edge(900, 100);

        let grid = Grid::try_from(&graph).expect("Expected a valid grid");

        assert_eq!(grid.positions().count(), 4);
        assert_grid_matches_graph(&graph, &grid);
    }

    #[test]
    fn should_convert_graph_with_string_nodes() {
        let mut graph = Graph::undirected();

        graph.add_edge(String::from("a"), String::from("b"));
        graph.add_edge(String::from("b"), String::from("c"));
        graph.add_edge(String::from("c"), String::from("d"));
        graph.add_edge(String::from("d"), String::from("a"));

        let grid = Grid::try_from(&graph).expect("Expected a valid grid with String nodes");

        assert_grid_matches_graph(&graph, &grid);
    }

    #[test]
    fn should_convert_graph_with_custom_node_type() {
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        struct Node {
            id: usize,
        }

        let mut graph = Graph::undirected();

        graph.add_edge(Node { id: 1 }, Node { id: 2 });
        graph.add_edge(Node { id: 2 }, Node { id: 3 });
        graph.add_edge(Node { id: 3 }, Node { id: 4 });
        graph.add_edge(Node { id: 4 }, Node { id: 1 });

        let grid = Grid::try_from(&graph).expect("Expected a valid grid with custom nodes");

        assert_grid_matches_graph(&graph, &grid);
    }

    // ========================================
    // Conversion traits
    // ========================================

    #[test]
    fn should_support_try_into() {
        let graph = create_grid_graph(3, 4);

        let result: Result<Grid<usize>, GridConversionError> = (&graph).try_into();

        let grid = result.expect("Expected successful TryInto");

        assert_grid_matches_graph(&graph, &grid);
    }

    #[test]
    fn should_not_modify_original_graph() {
        let graph = create_grid_graph(4, 4);

        let nodes_before = graph.node_count();
        let edges_before = graph.edge_count();

        let grid = Grid::try_from(&graph).expect("Expected successful conversion");

        assert_eq!(graph.node_count(), nodes_before);
        assert_eq!(graph.edge_count(), edges_before);

        assert_grid_matches_graph(&graph, &grid);
    }

    #[test]
    fn should_support_repeated_conversion() {
        let graph = create_grid_graph(4, 5);

        for _ in 0..10 {
            let grid = Grid::try_from(&graph).expect("Expected successful conversion");

            assert_grid_matches_graph(&graph, &grid);
        }
    }

    // ========================================
    // Empty and directed graphs
    // ========================================

    #[test]
    fn should_reject_empty_graph() {
        let graph = Graph::<usize>::undirected();

        assert!(matches!(
            Grid::try_from(&graph),
            Err(GridConversionError::EmptyGraph)
        ));
    }

    #[test]
    fn should_reject_directed_graph() {
        let mut graph = Graph::directed();

        graph.add_edge(1, 2);
        graph.add_edge(2, 3);
        graph.add_edge(3, 4);
        graph.add_edge(4, 1);

        assert!(matches!(
            Grid::try_from(&graph),
            Err(GridConversionError::DirectedGraph)
        ));
    }

    // ========================================
    // Invalid node degrees
    // ========================================

    #[test]
    fn should_reject_single_node() {
        let mut graph = Graph::undirected();
        graph.add_node(1);

        assert!(matches!(
            Grid::try_from(&graph),
            Err(GridConversionError::InvalidNodeDegree)
        ));
    }

    #[test]
    fn should_reject_graph_with_isolated_node() {
        let mut graph = create_grid_graph(3, 3);
        graph.add_node(100);

        assert!(matches!(
            Grid::try_from(&graph),
            Err(GridConversionError::InvalidNodeDegree)
        ));
    }

    #[test]
    fn should_reject_linear_graph() {
        let mut graph = Graph::undirected();

        for node in 0..5 {
            graph.add_edge(node, node + 1);
        }

        assert!(matches!(
            Grid::try_from(&graph),
            Err(GridConversionError::InvalidNodeDegree)
        ));
    }

    #[test]
    fn should_reject_node_with_degree_greater_than_four() {
        let mut graph = create_grid_graph(3, 3);

        graph.add_edge(4, 0);

        assert!(matches!(
            Grid::try_from(&graph),
            Err(GridConversionError::InvalidNodeDegree)
        ));
    }

    // ========================================
    // Invalid corner count
    // ========================================

    #[test]
    fn should_reject_triangle_graph() {
        let mut graph = Graph::undirected();

        graph.add_edge(1, 2);
        graph.add_edge(2, 3);
        graph.add_edge(3, 1);

        assert!(matches!(
            Grid::try_from(&graph),
            Err(GridConversionError::InvalidCornerCount)
        ));
    }

    #[test]
    fn should_reject_cycle_with_more_than_four_nodes() {
        let mut graph = Graph::undirected();

        for node in 0..6 {
            graph.add_edge(node, (node + 1) % 6);
        }

        assert!(matches!(
            Grid::try_from(&graph),
            Err(GridConversionError::InvalidCornerCount)
        ));
    }

    // ========================================
    // Disconnected graphs
    // ========================================

    #[test]
    fn should_reject_disconnected_graph() {
        // First component: cycle with four degree-2 nodes.
        let mut graph = create_grid_graph(2, 2);

        // Second component: K4 with four degree-3 nodes.
        for from in 4..8 {
            for to in (from + 1)..8 {
                graph.add_edge(from, to);
            }
        }

        assert_eq!(graph.node_count(), 8);
        assert_eq!(graph.edge_count(), 10);
        assert_eq!(graph.nodes_with_degree(2).count(), 4);

        assert!(matches!(
            Grid::try_from(&graph),
            Err(GridConversionError::DisconnectedGraph)
        ));
    }

    // ========================================
    // Invalid dimensions
    // ========================================

    #[test]
    fn should_reject_graph_with_impossible_dimensions() {
        // Complete bipartite graph K(2,4).
        let mut graph = Graph::undirected();

        for from in 0..2 {
            for to in 2..6 {
                graph.add_edge(from, to);
            }
        }

        assert_eq!(graph.node_count(), 6);
        assert_eq!(graph.edge_count(), 8);
        assert_eq!(graph.nodes_with_degree(2).count(), 4);
        assert!(graph.is_connected());

        assert!(matches!(
            Grid::try_from(&graph),
            Err(GridConversionError::InvalidDimensions)
        ));
    }

    // ========================================
    // Invalid topology
    // ========================================

    #[test]
    fn should_reject_invalid_topology_with_valid_dimensions() {
        // Two triangles connected by a bridge.
        let mut graph = Graph::undirected();

        graph.add_edge(0, 1);
        graph.add_edge(1, 2);
        graph.add_edge(2, 0);

        graph.add_edge(3, 4);
        graph.add_edge(4, 5);
        graph.add_edge(5, 3);

        graph.add_edge(2, 3);

        assert_eq!(graph.node_count(), 6);
        assert_eq!(graph.edge_count(), 7);
        assert_eq!(graph.nodes_with_degree(2).count(), 4);
        assert!(graph.is_connected());

        assert_eq!(
            determine_dimensions(graph.node_count(), graph.edge_count()),
            Some((2, 3))
        );

        assert!(matches!(
            Grid::try_from(&graph),
            Err(GridConversionError::InvalidTopology)
        ));
    }

    #[test]
    fn should_reject_grid_with_missing_edge() {
        let mut graph = create_grid_graph(3, 3);

        graph.remove_edge(&4, &5);

        assert!(Grid::try_from(&graph).is_err());
    }

    #[test]
    fn should_reject_grid_with_extra_edge() {
        let mut graph = create_grid_graph(3, 3);

        graph.add_edge(0, 8);

        assert!(Grid::try_from(&graph).is_err());
    }

    #[test]
    fn should_reject_grid_with_missing_node() {
        let mut graph = create_grid_graph(3, 3);

        graph.remove_node(&4);

        assert!(Grid::try_from(&graph).is_err());
    }
}
