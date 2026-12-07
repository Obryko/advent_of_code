use aoc_common::point::Point;
use aoc_common::search::dfs::postorder::dfs_postorder;
use aoc_common::vector::Vector2;
use aoc_toolkit::core::Day;
use std::collections::HashMap;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Location {
    Absolute(Point),
    Relative(String, Vector2),
    Between(String, String),
}

impl Location {
    fn dependencies(&self) -> Vec<&str> {
        match self {
            Self::Absolute(_) => vec![],
            Self::Relative(name, _) => vec![name],
            Self::Between(a, b) => vec![a, b],
        }
    }

    fn resolve(&self, resolved: &HashMap<&str, Point>) -> Point {
        match self {
            Self::Absolute(point) => *point,
            Self::Relative(name, vector) => *resolved.get(name.as_str()).unwrap() + *vector,
            Self::Between(a, b) => resolved
                .get(a.as_str())
                .zip(resolved.get(b.as_str()))
                .map(|(a, b)| a.midpoint(*b))
                .unwrap(),
        }
    }
}

impl FromStr for Location {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let tokens: Vec<_> = s.split_whitespace().collect();

        match tokens.as_slice() {
            ["at", point] => point.parse().map(Self::Absolute).map_err(|_| ()),
            [offset, "from", name] => offset
                .parse()
                .map(|vector| Self::Relative(name.to_string(), vector))
                .map_err(|_| ()),
            ["between", a, "and", b] => Ok(Self::Between(a.to_string(), b.to_string())),
            _ => Err(()),
        }
    }
}

#[derive(Default)]
pub struct Solver {
    locations: HashMap<String, Location>,
}

impl Solver {
    fn resolve(&self, value: &str) -> String {
        let orders: Vec<&str> =
            dfs_postorder(&value, |neighbor| self.locations[*neighbor].dependencies());
        let mut resolved: HashMap<&str, Point> = HashMap::new();
        for name in orders {
            resolved.insert(name, self.locations[name].resolve(&resolved));
        }
        resolved
            .get(value)
            .map_or_default(ToString::to_string)
            .replace(['(', ')'], "")
    }
}

impl Day for Solver {
    fn parse(&mut self, data: String) {
        self.locations = data
            .lines()
            .map(|line| {
                let (name, instruction) = line.split_once(" is ").unwrap();

                (name.to_owned(), instruction.parse::<Location>().unwrap())
            })
            .collect();
    }

    fn task1(&self) -> String {
        self.resolve("SHOVEL")
    }

    fn task2(&self) -> String {
        self.resolve("X")
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    // Paste the public puzzle examples here (they may differ between parts).
    const DATA: &str = "A is at 10606,13707\nB is +17,-161 from A\nC is -91,+60 from D\nE is at 10379,13888\nG is +0,-0 from H\nSHOVEL is between F and C\nF is at 9960,13817\nD is between E and B";

    #[test]
    fn task1() {
        let mut solver = Solver::default();
        solver.parse(DATA.to_owned());
        assert_eq!(solver.resolve("SHOVEL"), "10185,13797");
    }
}
