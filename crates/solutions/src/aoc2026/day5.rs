use aoc_toolkit::core::Day;
use std::collections::HashSet;
use std::convert::TryFrom;
use std::num::NonZeroU64;

#[derive(Default)]
pub struct Solver {
    buttons: Vec<Button>,
}

impl Day for Solver {
    fn parse(&mut self, data: String) {
        self.buttons = data
            .split_whitespace()
            .map(Button::try_from)
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
    }

    fn task1(&self) -> String {
        self.solve(Some(3), None)
    }

    fn task2(&self) -> String {
        self.solve(None, Some(9999))
    }
}

impl Solver {
    fn solve(&self, max_presses: Option<u64>, max_value: Option<u64>) -> String {
        let mut visited = HashSet::from([Display::default()]);
        let mut frontier: Vec<Display> = vec![Display::default()];

        let max_presses = max_presses.unwrap_or(u64::MAX);
        let max_value = max_value.unwrap_or(u64::MAX);

        for _ in 0..max_presses {
            let mut next_frontier = vec![];

            for value in frontier {
                for button in &self.buttons {
                    let next = value.apply(*button);

                    if next.0 <= max_value && visited.insert(next) {
                        next_frontier.push(next);
                    }
                }
            }
            frontier = next_frontier;
            if frontier.is_empty() {
                break;
            }
        }

        visited
            .iter()
            .map(|display| display.0)
            .sum::<u64>()
            .to_string()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(NonZeroU64),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl TryFrom<&str> for Button {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let value = value
            .strip_prefix('[')
            .and_then(|v| v.strip_suffix(']'))
            .ok_or(())?;

        match value {
            "oct" => Ok(Self::Octal),
            "bksp" => Ok(Self::Backspace),

            v if let Some(mul) = v.strip_prefix('*') => {
                mul.parse().map(Self::Multiply).map_err(|_| ())
            }

            v if let Some(div) = v.strip_prefix('/') => {
                div.parse().map(Self::Divide).map_err(|_| ())
            }

            v if let Some((from, to)) = v.split_once("->") => {
                let from: u8 = from.parse().map_err(|_| ())?;
                let to: u8 = to.parse().map_err(|_| ())?;

                if from > 9 || to > 9 {
                    return Err(());
                }

                Ok(Button::Replace(from, to))
            }

            v => v.parse::<u64>().map(Self::Append).map_err(|_| ()),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
struct Display(u64);

impl Display {
    fn append(self, value: u64) -> Self {
        let digits = value.checked_ilog10().unwrap_or(0) + 1;

        Self(self.0 * 10_u64.pow(digits) + value)
    }
    fn multiply(self, value: u64) -> Self {
        Self(self.0 * value)
    }
    fn divide(self, value: NonZeroU64) -> Self {
        Self(self.0 / value)
    }
    fn transform_digits(self, radix: u64, transform: impl Fn(u64) -> u64) -> Self {
        let mut value = self.0;
        let mut result = 0;
        let mut place = 1;

        loop {
            let digit = value % radix;

            result += transform(digit) * place;
            value /= radix;

            if value == 0 {
                break;
            }

            place *= 10;
        }

        Self(result)
    }
    fn replace(self, from: u8, to: u8) -> Self {
        self.transform_digits(10, |digit| {
            if digit == u64::from(from) {
                u64::from(to)
            } else {
                digit
            }
        })
    }
    fn octal(self) -> Self {
        self.transform_digits(8, std::convert::identity)
    }
    fn backspace(self) -> Self {
        Self(self.0 / 10)
    }

    fn apply(self, button: Button) -> Self {
        match button {
            Button::Append(value) => self.append(value),
            Button::Multiply(value) => self.multiply(value),
            Button::Divide(value) => self.divide(value),
            Button::Replace(from, to) => self.replace(from, to),
            Button::Octal => self.octal(),
            Button::Backspace => self.backspace(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn task1() {
        let data: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let mut solver = Solver::default();
        solver.parse(data.to_owned());
        assert_eq!(solver.task1(), "4268");
    }

    #[test]
    fn task2() {
        let data: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let mut solver = Solver::default();
        solver.parse(data.to_owned());
        assert_eq!(solver.task2(), "35332647");
    }
}
