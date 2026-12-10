use super::{IndexedWorklist, Worklist};
use crate::geometry::Point;

#[derive(Debug, Clone)]
pub struct GridWorklist {
    width: usize,
    height: usize,
    inner: IndexedWorklist,
}

impl GridWorklist {
    pub fn new(width: usize, height: usize) -> Self {
        let size = width.checked_mul(height).expect("Grid size overflow");

        Self {
            width,
            height,
            inner: IndexedWorklist::new(size),
        }
    }

    fn index(&self, point: Point) -> Option<usize> {
        let x = usize::try_from(point.x).ok()?;
        let y = usize::try_from(point.y).ok()?;

        if x >= self.width || y >= self.height {
            return None;
        }

        Some(y * self.width + x)
    }

    fn point(&self, index: usize) -> Point {
        Point::new(
            i64::try_from(index % self.width).unwrap(),
            i64::try_from(index / self.width).unwrap(),
        )
    }
}

impl Worklist<Point> for GridWorklist {
    fn push_front(&mut self, item: Point) -> bool {
        let index = self.index(item).expect("Point outside worklist grid");

        self.inner.push_front(index)
    }

    fn push_back(&mut self, item: Point) -> bool {
        let index = self.index(item).expect("Point outside worklist grid");

        self.inner.push_back(index)
    }

    fn pop_front(&mut self) -> Option<Point> {
        let index = self.inner.pop_front()?;
        Some(self.point(index))
    }

    fn contains(&self, item: &Point) -> bool {
        self.index(*item)
            .is_some_and(|index| self.inner.contains(&index))
    }

    fn len(&self) -> usize {
        self.inner.len()
    }
}
