use aoc_toolkit::core::Day;

#[derive(Default)]
pub struct Solver {
    barcodes: Vec<Barcode>,
}

impl Day for Solver {
    fn parse(&mut self, data: String) {
        self.barcodes = data.lines().map(|l| Barcode::from(l)).collect();
    }

    fn task1(&self) -> String {
        self.barcodes.iter()
            .map(|b| b.find_sequence().unwrap_or(0))
            .sum::<usize>()
            .to_string()
    }

    fn task2(&self) -> String {
        let barcode: Barcode = Barcode::from_iter(self.barcodes.iter());
        barcode.find_sequence().unwrap_or(0).to_string()
    }
}

#[derive(Default)]
struct Barcode(String);

impl Barcode {

    pub fn new(barcode: String) -> Barcode {
        Self(barcode)
    }

    fn find_sequence(&self) -> Option<usize> {
        let mut pattern = vec![b'?'; self.len()];
        let known = self.known_chars();
        (1..=self.len()).find(|&k| {
            pattern[..k].fill(b'?');
            known.iter().all(|&(i, c)| {
                let value = &mut pattern[i % k];
                if *value == b'?' {
                    *value = c;
                }

                *value == c
            })
        })
    }

    fn known_chars(&self) -> Vec<(usize, u8)> {
        self.0.bytes()
            .enumerate()
            .filter(|c| c.1 != b'?')
            .collect()
    }

    fn len(&self) -> usize {
        self.0.len()
    }

}

impl<'a> FromIterator<&'a Barcode> for Barcode {
    fn from_iter<I: IntoIterator<Item = &'a Barcode>>(iter: I) -> Self {
        let mut combined = String::new();
        for b in iter {
            combined.push_str(&b.0);
        }
        Barcode(combined)
    }
}

impl From<&str> for Barcode {
    fn from(s: &str) -> Self {
        Self::new(s.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_PART1: &str = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
    const EXAMPLE_PART2: &str = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";

    #[test]
    fn task1() {
        let mut solver = Solver::default();
        solver.parse(EXAMPLE_PART1.to_owned());
        assert_eq!(solver.task1(), "16");
    }

    #[test]
    fn task2() {
        let mut solver = Solver::default();
        solver.parse(EXAMPLE_PART2.to_owned());
        assert_eq!(solver.task2(), "16");
    }
}
