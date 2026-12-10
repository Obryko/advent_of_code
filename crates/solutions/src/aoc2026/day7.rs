use aoc_common::algebra::gauss_jordan::solve_gauss_jordan;
use aoc_common::algebra::matrix::Matrix;
use aoc_common::geometry::point::Point;
use aoc_common::geometry::vector::Vector2;
use aoc_toolkit::core::Day;
use std::collections::HashMap;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Constraint {
    Absolute {
        name: String,
        position: Point,
    },
    Relative {
        name: String,
        reference: String,
        offset: Vector2,
    },
    Between {
        name: String,
        first: String,
        second: String,
    },
}

impl Constraint {
    fn participants(&self) -> impl Iterator<Item = &str> {
        match self {
            Self::Absolute { name, .. } => [Some(name.as_str()), None, None],
            Self::Relative {
                name, reference, ..
            } => [Some(name.as_str()), Some(reference.as_str()), None],
            Self::Between {
                name,
                first,
                second,
            } => [
                Some(name.as_str()),
                Some(first.as_str()),
                Some(second.as_str()),
            ],
        }
        .into_iter()
        .flatten()
    }

    fn write_equation(&self, row: &mut [f64], columns: &HashMap<&str, usize>) {
        let rhs_x = columns.len();
        let rhs_y = rhs_x + 1;
        match self {
            Constraint::Absolute { name, position } => {
                row[columns[name.as_str()]] += 1.0;
                row[rhs_x] = position.x as f64;
                row[rhs_y] = position.y as f64;
            }
            Constraint::Relative {
                name,
                reference,
                offset,
            } => {
                row[columns[name.as_str()]] += 1.0;
                row[columns[reference.as_str()]] -= 1.0;
                row[rhs_x] = offset.x as f64;
                row[rhs_y] = offset.y as f64;
            }
            Constraint::Between {
                name,
                first,
                second,
            } => {
                row[columns[name.as_str()]] += 2.0;
                row[columns[first.as_str()]] -= 1.0;
                row[columns[second.as_str()]] -= 1.0;
                row[rhs_x] = 0f64;
                row[rhs_y] = 0f64;
            }
        }
    }
}

impl FromStr for Constraint {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let tokens: Vec<_> = s.split_whitespace().collect();

        match tokens.as_slice() {
            [name, "is", "at", point] => point
                .parse()
                .map(|position| Self::Absolute {
                    name: name.to_string(),
                    position,
                })
                .map_err(|_| ()),
            [name, "is", offset, "from", reference] => offset
                .parse()
                .map(|offset| Self::Relative {
                    name: name.to_string(),
                    reference: reference.to_string(),
                    offset,
                })
                .map_err(|_| ()),
            [name, "is", "between", first, "and", secound] => Ok(Self::Between {
                name: name.to_string(),
                first: first.to_string(),
                second: secound.to_string(),
            }),
            _ => Err(()),
        }
    }
}

#[derive(Default)]
pub struct Solver {
    constraints: Vec<Constraint>,
}

impl Solver {
    fn build_columns(&self) -> HashMap<&str, usize> {
        let mut columns = HashMap::new();

        for constraint in &self.constraints {
            for participant in constraint.participants() {
                let next = columns.len();
                columns.entry(participant).or_insert(next);
            }
        }

        columns
    }

    fn build_matrix(&self, columns: &HashMap<&str, usize>) -> Matrix<f64> {
        let variable_cols = columns.len();

        let mut matrix = Matrix::new(self.constraints.len(), variable_cols + 2, 0.0_f64);

        for (row, constraint) in self.constraints.iter().enumerate() {
            constraint.write_equation(matrix.row_mut(row), columns);
        }

        matrix
    }

    fn resolve(&self, name: &str) -> Option<Point<f64>> {
        let columns = self.build_columns();
        let variable_col = *columns.get(name)?;

        let variable_cols = columns.len();
        let solution = solve_gauss_jordan(&self.build_matrix(&columns), variable_cols)?;

        solution
            .resolve(variable_col, variable_cols)
            .zip(solution.resolve(variable_col, variable_cols + 1))
            .map(Point::from)
    }
}

impl Day for Solver {
    fn parse(&mut self, data: String) {
        self.constraints = data
            .lines()
            .map(str::parse::<Constraint>)
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
    }

    fn task1(&self) -> String {
        self.resolve("SHOVEL").unwrap().to_string()
    }

    fn task2(&self) -> String {
        self.resolve("X").unwrap().to_string()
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
        assert_eq!(
            solver.resolve("SHOVEL"),
            Some(Point::new(10185f64, 13797f64))
        );
    }
}
