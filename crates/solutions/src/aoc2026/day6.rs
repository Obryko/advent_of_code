use aoc_common::geometry::grid::Grid;
use aoc_common::geometry::point::Point;
use aoc_common::geometry::vector::Vector2;
use aoc_common::graph::Graph;
use aoc_common::search::bfs::multi_source_bfs;
use aoc_toolkit::core::Day;
use std::collections::HashMap;

#[derive(Default)]
pub struct Solver {
    graph: Graph<u32>,
}

impl Day for Solver {
    fn parse(&mut self, data: String) {
        data.lines()
            .map(|l| {
                l.split_once('-')
                    .map(|(a, b)| {
                        (
                            a.parse::<u32>().unwrap(),
                            b.split(',')
                                .map(|d| d.parse::<u32>().unwrap())
                                .collect::<Vec<_>>(),
                        )
                    })
                    .unwrap()
            })
            .flat_map(|(node, nodes)| {
                nodes
                    .iter()
                    .map(|n| (node, *n))
                    .collect::<Vec<(u32, u32)>>()
            })
            .for_each(|(from, to)| {
                self.graph.add_edge(from, to);
            });
    }

    fn task1(&self) -> String {
        let border: Vec<&u32> = self
            .graph
            .nodes()
            .filter(|node| self.graph.degree(node) < Some(4))
            .collect();

        multi_source_bfs(border, |node| self.graph.neighbors(node))
            .iter()
            .max_by_key(|(_, distance)| **distance)
            .unwrap()
            .0
            .to_string()
    }

    fn task2(&self) -> String {
        let known_nodes = HashMap::from([
            (1, Point::new(47, 30)),
            (2, Point::new(29, 59)),
            (3, Point::new(56, 35)),
        ]);
        self.find_coords_of(&known_nodes, 2026).to_string()
    }
}

impl Solver {
    fn find_coords_of(&self, known_nodes: &HashMap<u32, Point>, target: u32) -> Point {
        let grid: Grid<u32> = Grid::try_from(&self.graph).unwrap();

        let local_anchor = grid.find(&1).unwrap();
        let world_anchor = *known_nodes.get(&1).unwrap();

        let world_vectors: [Vector2; 2] = [
            *known_nodes.get(&2).unwrap() - world_anchor,
            *known_nodes.get(&3).unwrap() - world_anchor,
        ];

        let local_vectors: [Vector2; 2] = [
            grid.find(&2).unwrap() - local_anchor,
            grid.find(&3).unwrap() - local_anchor,
        ];

        let orientation = [false, true]
            .into_iter()
            .flat_map(|reflected| (0..4).map(move |quarter_turns| (reflected, quarter_turns)))
            .find(|(reflected, quarter_turns)| {
                let local_vectors =
                    local_vectors.map(|v| Self::apply_orientation(v, *reflected, *quarter_turns));

                local_vectors == world_vectors
            })
            .unwrap();

        let displacement = Self::apply_orientation(
            grid.find(&target).unwrap() - local_anchor,
            orientation.0,
            orientation.1,
        );

        world_anchor + displacement
    }

    fn apply_orientation(mut vector: Vector2, reflected: bool, quarter_turns: u8) -> Vector2 {
        if reflected {
            vector = vector.reflect_x();
        }

        for _ in 0..quarter_turns {
            vector = vector.rotate_ccw();
        }

        vector
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Paste the public puzzle examples here (they may differ between parts).
    const DATA: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

    #[test]
    fn task1() {
        let mut solver = Solver::default();
        solver.parse(DATA.to_owned());
        assert_eq!(solver.task1(), "6");
    }

    #[test]
    fn task2() {
        let mut solver = Solver::default();
        let known_nodes = HashMap::from([
            (1, Point::new(11, 20)),
            (2, Point::new(10, 22)),
            (3, Point::new(12, 20)),
        ]);
        solver.parse(DATA.to_owned());
        assert_eq!(solver.find_coords_of(&known_nodes, 7), Point::new(12, 22));
    }
}
