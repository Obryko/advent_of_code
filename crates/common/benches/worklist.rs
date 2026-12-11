use aoc_common::csp::worklist::{GridWorklist, HashWorklist, IndexedWorklist, Worklist};
use aoc_common::geometry::Point;
use std::hint::black_box;
use std::time::Instant;

const WIDTH: usize = 100;
const HEIGHT: usize = 100;
const ITERATIONS: usize = 100;

fn benchmark<T: Copy, W: Worklist<T>>(name: &str, items: &[T], create: impl Fn() -> W) {
    let start = Instant::now();

    for _ in 0..ITERATIONS {
        let mut worklist = create();

        for &item in items {
            black_box(worklist.push_back(item));
            black_box(worklist.push_back(item));
        }

        while let Some(item) = worklist.pop_front() {
            black_box(item);
        }
    }

    println!(
        "{name}: {:?}",
        start.elapsed() / u32::try_from(ITERATIONS).unwrap()
    );
}

fn main() {
    let indices: Vec<_> = (0..WIDTH * HEIGHT).collect();

    let points: Vec<_> = indices
        .iter()
        .map(|&index| Point::new((index % WIDTH) as i64, (index / WIDTH) as i64))
        .collect();

    benchmark("HashWorklist<Point>", &points, HashWorklist::new);

    benchmark("HashWorklist<usize>", &indices, HashWorklist::new);

    benchmark("IndexedWorklist", &indices, || {
        IndexedWorklist::new(WIDTH * HEIGHT)
    });

    benchmark("GridWorklist", &points, || GridWorklist::new(WIDTH, HEIGHT));
}
