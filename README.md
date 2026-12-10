# Advent Of Code - Solutions

My Advent of Code solutions, powered by
[AOC Toolkit](https://github.com/KyrboForge/aoc-toolkit).

## Getting started

Install AOC Toolkit and the required language toolchain.

## Usage

Run the latest registered solution:

```sh
aoc run
```

Run a specific year and day:

```sh
aoc run --year 2026 --day 1
```

Run a specific part:

```sh
aoc run --year 2026 --day 1 --part 2
```

Run all registered solutions:

```sh
aoc run --all
```

<!-- aoc-toolkit:progress:start -->
### Advent of Code progress

| Year | Stars | Completion |
| :--- | :---: | :---: |
| **[2026](https://adventofcode.com/2026)** | ⭐ 18/24 | 75% |
| **[2023](https://adventofcode.com/2023)** | ⭐ 21/50 | 42% |
| **[2022](https://adventofcode.com/2022)** | ⭐ 12/50 | 24% |
| **[2015](https://adventofcode.com/2015)** | ⭐ 14/50 | 28% |

#### Daily progress

| Year | 01 | 02 | 03 | 04 | 05 | 06 | 07 | 08 | 09 | 10 | 11 |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **[2026](https://adventofcode.com/2026)** | [⭐⭐](https://adventofcode.com/2026/day/1) | [⭐⭐](https://adventofcode.com/2026/day/2) | [⭐⭐](https://adventofcode.com/2026/day/3) | [⭐⭐](https://adventofcode.com/2026/day/4) | [⭐⭐](https://adventofcode.com/2026/day/5) | [⭐⭐](https://adventofcode.com/2026/day/6) | [⭐⭐](https://adventofcode.com/2026/day/7) | [⭐⭐](https://adventofcode.com/2026/day/8) | [⭐⭐](https://adventofcode.com/2026/day/9) | — | — |
| **[2023](https://adventofcode.com/2023)** | [⭐⭐](https://adventofcode.com/2023/day/1) | [⭐⭐](https://adventofcode.com/2023/day/2) | [⭐⭐](https://adventofcode.com/2023/day/3) | [⭐⭐](https://adventofcode.com/2023/day/4) | [⭐⭐](https://adventofcode.com/2023/day/5) | [⭐⭐](https://adventofcode.com/2023/day/6) | [⭐⭐](https://adventofcode.com/2023/day/7) | [⭐⭐](https://adventofcode.com/2023/day/8) | [⭐⭐](https://adventofcode.com/2023/day/9) | [⭐⭐](https://adventofcode.com/2023/day/10) | [⭐☆](https://adventofcode.com/2023/day/11) |
| **[2022](https://adventofcode.com/2022)** | [⭐⭐](https://adventofcode.com/2022/day/1) | [⭐⭐](https://adventofcode.com/2022/day/2) | [⭐⭐](https://adventofcode.com/2022/day/3) | [⭐⭐](https://adventofcode.com/2022/day/4) | [⭐⭐](https://adventofcode.com/2022/day/5) | [⭐⭐](https://adventofcode.com/2022/day/6) | [☆☆](https://adventofcode.com/2022/day/7) | — | — | — | — |
| **[2015](https://adventofcode.com/2015)** | [⭐⭐](https://adventofcode.com/2015/day/1) | [⭐⭐](https://adventofcode.com/2015/day/2) | [⭐⭐](https://adventofcode.com/2015/day/3) | [⭐⭐](https://adventofcode.com/2015/day/4) | [⭐⭐](https://adventofcode.com/2015/day/5) | [⭐⭐](https://adventofcode.com/2015/day/6) | [⭐⭐](https://adventofcode.com/2015/day/7) | — | — | — | — |

⭐ earned · ☆ not earned · ? not verified · — no activity · ≥ partial snapshot
<!-- aoc-toolkit:progress:end -->

## Project structure

- Solution files are organized by year and day.
- Reusable utilities belong in the common module.
- Puzzle inputs are downloaded on demand and stored in a shared,
  account-specific system cache outside the project.
- Project configuration is stored in `aoc.toml`.

## Learning philosophy

All puzzle solutions are implemented independently.

AI assistance is limited to conceptual hints, explanations,
code review and explicitly requested infrastructure work.

See [AGENTS.md](AGENTS.md) for detailed guidelines.

## Resources

- [Advent of Code](https://adventofcode.com/)
- [AOC Toolkit](https://github.com/KyrboForge/aoc-toolkit)
- Inspired by [@UncleScientist](https://github.com/UncleScientist/aoclib-rs)
