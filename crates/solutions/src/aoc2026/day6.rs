use aoc_common::graph::Graph;
use aoc_common::search::bfs::multi_source_bfs;
use aoc_toolkit::core::Day;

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
        todo!()
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    // Paste the public puzzle examples here (they may differ between parts).
    const EXAMPLE_PART1: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
    const EXAMPLE_PART2: &str = "";

    #[test]
    fn task1() {
        let mut solver = Solver::default();
        solver.parse(EXAMPLE_PART1.to_owned());
        assert_eq!(solver.task1(), "6");
    }

    #[test]
    #[ignore = "fill in the example and expected answer, then remove ignore"]
    fn test_part2_example() {
        let mut solver = Solver::default();
        solver.parse(EXAMPLE_PART2.to_owned());
        assert_eq!(solver.task2(), "TODO");
    }
}
