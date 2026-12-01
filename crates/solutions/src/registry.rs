// Managed by AOC Toolkit. Do not edit manually.
// aoc-toolkit: years=2015,2022,2023

use aoc_toolkit::core::Registry;

#[path = "aoc2015/mod.rs"]
mod y2015;
#[path = "aoc2022/mod.rs"]
mod y2022;
#[path = "aoc2023/mod.rs"]
mod y2023;

#[rustfmt::skip]
pub static REGISTRY: Registry = Registry::new(&[
    y2015::DAYS,
    y2022::DAYS,
    y2023::DAYS
]);
