// Managed by AOC Toolkit. Do not edit manually.
// aoc-toolkit: years=2015,2022,2023,2026

use aoc_toolkit::core::Registry;

#[path = "aoc2015/mod.rs"]
mod y2015;

#[path = "aoc2022/mod.rs"]
mod y2022;

#[path = "aoc2023/mod.rs"]
mod y2023;

#[path = "aoc2026/mod.rs"]
mod y2026;

#[rustfmt::skip]
pub static REGISTRY: Registry = Registry::new(&[
    y2015::DAYS,
    y2022::DAYS,
    y2023::DAYS,
    y2026::DAYS,
]);
