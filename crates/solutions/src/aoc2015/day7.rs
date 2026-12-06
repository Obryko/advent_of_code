use aoc_toolkit::core::Day;
use std::collections::HashMap;
use std::str::FromStr;

#[derive(Default)]
pub struct Solver {
    instructions: HashMap<String, Instruction>,
}

impl Solver {
    fn evaluate(&self, wire: &str) -> u16 {
        self.evaluate_cached(wire, &mut HashMap::new())
    }

    fn resolve(&self, operand: &Operand, cache: &mut HashMap<String, u16>) -> u16 {
        match operand {
            Operand::Value(value) => *value,
            Operand::Wire(wire) => self.evaluate_cached(wire, cache),
        }
    }

    fn evaluate_cached(&self, wire: &str, cache: &mut HashMap<String, u16>) -> u16 {
        if let Some(&value) = cache.get(wire) {
            return value;
        }

        let value = self.instructions[wire].evaluate(|operand| self.resolve(operand, cache));

        cache.insert(wire.to_owned(), value);

        value
    }
}

impl Day for Solver {
    fn parse(&mut self, data: String) {
        self.instructions = data
            .lines()
            .map(|l| {
                let (instruction, wire) = l.split_once(" -> ").unwrap();
                (
                    wire.to_string(),
                    Instruction::from_str(instruction).unwrap(),
                )
            })
            .collect();
    }

    fn task1(&self) -> String {
        self.evaluate("a").to_string()
    }

    fn task2(&self) -> String {
        let b = self.evaluate("a");
        self.evaluate_cached("a", &mut HashMap::from([("b".to_owned(), b)]))
            .to_string()
    }
}

enum Operand {
    Value(u16),
    Wire(String),
}

impl FromStr for Operand {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Ok(value) = s.parse::<u16>() {
            return Ok(Self::Value(value));
        }

        if !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase()) {
            return Ok(Self::Wire(s.to_owned()));
        }

        Err(())
    }
}

enum Instruction {
    Assign(Operand),
    And(Operand, Operand),
    Or(Operand, Operand),
    Not(Operand),
    LShift(Operand, u8),
    RShift(Operand, u8),
}

impl Instruction {
    fn evaluate(&self, mut resolve: impl FnMut(&Operand) -> u16) -> u16 {
        match self {
            Self::Assign(a) => resolve(a),
            Self::Not(a) => !resolve(a),
            Self::And(a, b) => resolve(a) & resolve(b),
            Self::Or(a, b) => resolve(a) | resolve(b),
            Self::LShift(a, b) => resolve(a) << b,
            Self::RShift(a, b) => resolve(a) >> b,
        }
    }
}

impl FromStr for Instruction {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let tokens: Vec<_> = s.split_whitespace().collect();
        match tokens.as_slice() {
            [a] => Ok(Self::Assign(Operand::from_str(a)?)),
            ["NOT", a] => Ok(Self::Not(Operand::from_str(a)?)),
            [a, "AND", b] => Ok(Self::And(Operand::from_str(a)?, Operand::from_str(b)?)),
            [a, "OR", b] => Ok(Self::Or(Operand::from_str(a)?, Operand::from_str(b)?)),
            [a, "LSHIFT", n] => {
                let n = u8::from_str(n).map_err(|_| ())?;
                Ok(Self::LShift(Operand::from_str(a)?, n))
            }
            [a, "RSHIFT", n] => {
                let n = u8::from_str(n).map_err(|_| ())?;
                Ok(Self::RShift(Operand::from_str(a)?, n))
            }
            _ => Err(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_PART2: &str = "";

    #[test]
    fn task1() {
        let data = "123 -> x\n456 -> y\nx AND y -> d\nx OR y -> e\nx LSHIFT 2 -> f\ny RSHIFT 2 -> g\nNOT x -> h\nNOT y -> i";
        let mut solver = Solver::default();
        solver.parse(data.to_owned());
        assert_eq!(solver.evaluate("d"), 72);
        assert_eq!(solver.evaluate("e"), 507);
        assert_eq!(solver.evaluate("f"), 492);
        assert_eq!(solver.evaluate("g"), 114);
        assert_eq!(solver.evaluate("h"), 65412);
        assert_eq!(solver.evaluate("i"), 65079);
        assert_eq!(solver.evaluate("x"), 123);
        assert_eq!(solver.evaluate("y"), 456);
    }
}
