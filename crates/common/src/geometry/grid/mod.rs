use crate::geometry::point::Point;
use std::error::Error;
use std::fmt::Display;
use std::ops::{Index, IndexMut};

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Grid<T> {
    cells: Vec<T>,
    width: usize,
    height: usize,
}

impl<T> Default for Grid<T> {
    fn default() -> Self {
        Self {
            cells: Vec::new(),
            width: 0,
            height: 0,
        }
    }
}

impl<T> Grid<T> {
    pub fn new(width: usize, height: usize, value: T) -> Self
    where
        T: Clone,
    {
        let size = width.checked_mul(height).expect("Grid dimensions overflow");

        Self {
            cells: vec![value; size],
            width,
            height,
        }
    }

    pub fn parse<F>(input: &str, mapper: F) -> Self
    where
        F: FnMut(char) -> T,
    {
        Self::try_parse(input, mapper).expect("Invalid grid")
    }

    #[must_use]
    pub fn width(&self) -> usize {
        self.width
    }
    #[must_use]
    pub fn height(&self) -> usize {
        self.height
    }
    #[must_use]
    pub fn len(&self) -> usize {
        self.cells.len()
    }
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }
    #[must_use]
    pub fn contains(&self, point: Point) -> bool {
        self.cell_index(point).is_some()
    }
    #[must_use]
    pub fn get(&self, point: Point) -> Option<&T> {
        let index = self.cell_index(point)?;
        self.cells.get(index)
    }

    pub fn set(&mut self, point: Point, value: T) {
        let index = self.cell_index(point).unwrap();
        self.cells[index] = value;
    }

    pub fn get_mut(&mut self, point: Point) -> Option<&mut T> {
        let index = self.cell_index(point)?;
        self.cells.get_mut(index)
    }

    pub fn positions(&self) -> impl Iterator<Item = Point> + '_ {
        (0..self.height).flat_map(move |y| {
            (0..self.width)
                .map(move |x| Point::try_from((x, y)).expect("Grid coordinate exceeds i64"))
        })
    }

    pub fn neighbors4(&self, point: Point) -> impl Iterator<Item = Point> + '_ {
        self.neighbors(point.neighbors4())
    }

    pub fn neighbors8(&self, point: Point) -> impl Iterator<Item = Point> + '_ {
        self.neighbors(point.neighbors8())
    }

    fn neighbors<const N: usize>(&self, neighbors: [Point; N]) -> impl Iterator<Item = Point> + '_ {
        neighbors
            .into_iter()
            .filter(|&neighbor| self.contains(neighbor))
    }

    fn cell_index(&self, point: Point) -> Option<usize> {
        let (x, y): (usize, usize) = point.try_into().ok()?;
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(y * self.width + x)
    }

    #[must_use]
    pub fn find(&self, value: &T) -> Option<Point>
    where
        T: PartialEq,
    {
        self.positions()
            .find(|point| self.get(*point) == Some(value))
    }
}

impl<T: Display> Display for Grid<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.height {
            for x in 0..self.width {
                let point: Point = (x, y).try_into().expect("Point out of bounds");
                if let Some(value) = self.get(point) {
                    write!(f, "{value}")?;
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum GridError {
    EmptyRow {
        row: usize,
    },
    InconsistentWidth {
        expected: usize,
        actual: usize,
        row: usize,
    },
    EmptyGrid,
}
impl Error for GridError {}

impl Display for GridError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyGrid => write!(f, "Empty grid."),
            Self::EmptyRow { row } => write!(f, "Row {row} is empty."),
            Self::InconsistentWidth {
                expected,
                actual,
                row,
            } => write!(
                f,
                "Row {row} has inconsistent width. Expected {expected}, got {actual}."
            ),
        }
    }
}

impl<T, const W: usize, const H: usize> From<[[T; W]; H]> for Grid<T> {
    fn from(rows: [[T; W]; H]) -> Self {
        Self {
            width: W,
            height: H,
            cells: rows.into_iter().flatten().collect(),
        }
    }
}

impl<T: Clone> TryFrom<&[Vec<T>]> for Grid<T> {
    type Error = GridError;
    fn try_from(rows: &[Vec<T>]) -> Result<Self, Self::Error> {
        validate(rows)?;

        Ok(Self {
            width: rows[0].len(),
            height: rows.len(),
            cells: rows.iter().flatten().cloned().collect(),
        })
    }
}

impl<T> TryFrom<Vec<Vec<T>>> for Grid<T> {
    type Error = GridError;
    fn try_from(rows: Vec<Vec<T>>) -> Result<Self, Self::Error> {
        validate(rows.as_slice())?;

        Ok(Self {
            width: rows[0].len(),
            height: rows.len(),
            cells: rows.into_iter().flatten().collect(),
        })
    }
}

impl<T> Grid<T> {
    pub fn try_parse<F>(value: &str, mapper: F) -> Result<Self, GridError>
    where
        F: FnMut(char) -> T,
    {
        let data: Vec<Vec<char>> = value.lines().map(|row| row.chars().collect()).collect();

        validate(&data)?;

        Ok(Self {
            width: data[0].len(),
            height: data.len(),
            cells: data.into_iter().flatten().map(mapper).collect(),
        })
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.cells.iter()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.cells.iter_mut()
    }

    pub fn indexed_iter(&self) -> impl Iterator<Item = (Point, &T)> {
        self.positions().zip(self.cells.iter())
    }
    pub fn map<U>(&self, f: impl FnMut(&T) -> U) -> Grid<U> {
        Grid {
            width: self.width,
            height: self.height,
            cells: self.iter().map(f).collect(),
        }
    }
}

fn validate<T>(data: &[Vec<T>]) -> Result<(), GridError> {
    let first = data.first().ok_or(GridError::EmptyGrid)?;
    let width = first.len();

    for (row, cells) in data.iter().enumerate() {
        if cells.is_empty() {
            return Err(GridError::EmptyRow { row });
        }

        if cells.len() != width {
            return Err(GridError::InconsistentWidth {
                expected: width,
                actual: cells.len(),
                row,
            });
        }
    }

    Ok(())
}

impl<T> Index<Point> for Grid<T> {
    type Output = T;
    fn index(&self, point: Point) -> &Self::Output {
        self.get(point)
            .unwrap_or_else(|| panic!("Point {point:?} is outside of grid"))
    }
}

impl<T> IndexMut<Point> for Grid<T> {
    fn index_mut(&mut self, point: Point) -> &mut Self::Output {
        self.get_mut(point)
            .unwrap_or_else(|| panic!("Point {point:?} is outside of grid"))
    }
}

pub mod conversion;
#[cfg(test)]
mod tests;
