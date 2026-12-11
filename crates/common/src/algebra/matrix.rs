use std::iter::{Skip, StepBy};
use std::ops::{AddAssign, DivAssign, Index, IndexMut, Mul, MulAssign};
use std::slice::IterMut;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Matrix<T> {
    rows: usize,
    cols: usize,
    data: Vec<T>,
}

pub type ColumnMut<'a, T> = StepBy<Skip<IterMut<'a, T>>>;

impl<T> Matrix<T> {
    #[must_use]
    pub fn from_vec(rows: usize, cols: usize, data: Vec<T>) -> Self {
        assert_ne!(rows, 0, "rows must be non-zero");
        assert_ne!(cols, 0, "cols must be non-zero");
        assert_eq!(
            rows.checked_mul(cols),
            Some(data.len()),
            "invalid matrix dimensions"
        );

        Self { rows, cols, data }
    }

    #[must_use]
    pub fn rows(&self) -> usize {
        self.rows
    }

    #[must_use]
    pub fn cols(&self) -> usize {
        self.cols
    }

    #[must_use]
    pub fn shape(&self) -> (usize, usize) {
        (self.rows, self.cols)
    }

    #[must_use]
    pub fn row(&self, row: usize) -> &[T] {
        assert!(row < self.rows);

        let start = row * self.cols;
        &self.data[start..start + self.cols]
    }

    pub fn row_mut(&mut self, row: usize) -> &mut [T] {
        assert!(row < self.rows);

        let start = row * self.cols;
        &mut self.data[start..start + self.cols]
    }
}

impl<T: Clone> Matrix<T> {
    #[must_use]
    pub fn new(rows: usize, cols: usize, value: T) -> Self {
        assert_ne!(rows, 0, "rows must be non-zero");
        assert_ne!(cols, 0, "cols must be non-zero");
        let size = rows.checked_mul(cols).expect("matrix dimensions overflow");

        Self::from_vec(rows, cols, vec![value; size])
    }
}

impl<T, const R: usize, const C: usize> From<[[T; C]; R]> for Matrix<T> {
    fn from(data: [[T; C]; R]) -> Self {
        Self::from_vec(R, C, data.into_iter().flatten().collect())
    }
}

impl<T> Index<(usize, usize)> for Matrix<T> {
    type Output = T;

    fn index(&self, (row, col): (usize, usize)) -> &Self::Output {
        &self.row(row)[col]
    }
}

impl<T> IndexMut<(usize, usize)> for Matrix<T> {
    fn index_mut(&mut self, (row, col): (usize, usize)) -> &mut Self::Output {
        &mut self.row_mut(row)[col]
    }
}

pub trait MatrixIterator: DoubleEndedIterator + ExactSizeIterator {}

impl<I> MatrixIterator for I where I: DoubleEndedIterator + ExactSizeIterator {}

impl<T> Matrix<T> {
    pub fn swap_rows(&mut self, a: usize, b: usize) {
        assert!(a < self.rows && b < self.rows);

        for col in 0..self.cols {
            self.data.swap(a * self.cols + col, b * self.cols + col);
        }
    }

    pub fn iter_row(&self, row: usize) -> impl MatrixIterator<Item = &T> {
        self.row(row).iter()
    }

    pub fn iter_row_mut(&mut self, row: usize) -> impl MatrixIterator<Item = &mut T> {
        self.row_mut(row).iter_mut()
    }

    pub fn iter_col(&self, col: usize) -> impl MatrixIterator<Item = &T> {
        assert!(col < self.cols);

        self.data.iter().skip(col).step_by(self.cols)
    }

    pub fn iter_col_mut(&mut self, col: usize) -> ColumnMut<'_, T> {
        assert!(col < self.cols);

        self.data.iter_mut().skip(col).step_by(self.cols)
    }

    pub fn for_each_col_mut<F>(&mut self, mut f: F)
    where
        F: for<'a> FnMut(usize, ColumnMut<'a, T>),
    {
        for col in 0..self.cols {
            f(col, self.iter_col_mut(col));
        }
    }

    pub fn iter_rows(&self) -> impl MatrixIterator<Item = &[T]> {
        self.data.chunks_exact(self.cols)
    }

    pub fn iter_rows_mut(&mut self) -> impl MatrixIterator<Item = &mut [T]> {
        self.data.chunks_exact_mut(self.cols)
    }

    pub fn iter_cols(&self) -> impl MatrixIterator<Item = impl MatrixIterator<Item = &T>> {
        (0..self.cols).map(move |col| self.iter_col(col))
    }
    pub fn iter_cols_mut(
        &mut self,
    ) -> impl MatrixIterator<Item = impl MatrixIterator<Item = &mut T>> {
        let mut columns: Vec<Vec<&mut T>> = (0..self.cols)
            .map(|_| Vec::with_capacity(self.rows))
            .collect();

        for row in self.iter_rows_mut() {
            for (col, value) in row.iter_mut().enumerate() {
                columns[col].push(value);
            }
        }

        columns.into_iter().map(Vec::into_iter)
    }
}

impl<T: Clone + MulAssign> Matrix<T> {
    pub fn scale_row(&mut self, row: usize, factor: T) {
        for value in self.row_mut(row) {
            *value *= factor.clone();
        }
    }
}

impl<T> Matrix<T>
where
    T: Clone + AddAssign + Mul<Output = T>,
{
    pub fn add_scaled_row(&mut self, target: usize, source: usize, factor: T) {
        assert!(target < self.rows && source < self.rows);

        for col in 0..self.cols {
            let value = self[(source, col)].clone() * factor.clone();

            self[(target, col)] += value;
        }
    }
}

impl<T: Clone + DivAssign> Matrix<T> {
    pub fn divide_row(&mut self, row: usize, divisor: T) {
        for value in self.row_mut(row) {
            *value /= divisor.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_create_matrix() {
        let matrix = Matrix::new(2, 3, 0);

        assert_eq!(matrix.shape(), (2, 3));
        assert_eq!(matrix.row(0), &[0, 0, 0]);
    }

    #[test]
    fn should_create_matrix_from_array() {
        let matrix = Matrix::from([[1, 2, 3], [4, 5, 6]]);

        assert_eq!(matrix.shape(), (2, 3));
        assert_eq!(matrix[(1, 2)], 6);
    }

    #[test]
    fn should_modify_element() {
        let mut matrix = Matrix::new(2, 2, 0);

        matrix[(1, 0)] = 5;

        assert_eq!(matrix[(1, 0)], 5);
    }

    #[test]
    fn should_swap_rows() {
        let mut matrix = Matrix::from([[1, 2], [3, 4]]);

        matrix.swap_rows(0, 1);

        assert_eq!(matrix, Matrix::from([[3, 4], [1, 2],]));
    }

    #[test]
    fn should_scale_row() {
        let mut matrix = Matrix::from([[1, 2], [3, 4]]);

        matrix.scale_row(1, 2);

        assert_eq!(matrix.row(1), &[6, 8]);
    }

    #[test]
    fn should_add_scaled_row() {
        let mut matrix = Matrix::from([[1, 2, 3], [4, 5, 6]]);

        matrix.add_scaled_row(1, 0, -4);

        assert_eq!(matrix.row(1), &[0, -3, -6]);
        assert_eq!(matrix.row(0), &[1, 2, 3]);
    }

    #[test]
    fn should_divide_row() {
        let mut matrix = Matrix::from([[2.0, 4.0], [6.0, 8.0]]);

        matrix.divide_row(0, 2.0);

        assert_eq!(matrix.row(0), &[1.0, 2.0]);
    }

    #[test]
    #[should_panic(expected = "invalid matrix dimensions")]
    fn should_reject_invalid_dimensions() {
        let _ = Matrix::from_vec(2, 3, vec![1, 2, 3]);
    }

    #[test]
    #[should_panic]
    fn should_reject_invalid_column() {
        let matrix = Matrix::new(2, 2, 0);

        let _ = matrix[(0, 2)];
    }

    #[test]
    fn should_mutate_columns_without_collecting_references() {
        let mut matrix = Matrix::from([[1, 2, 3], [4, 5, 6]]);

        matrix.for_each_col_mut(|col, values| {
            for value in values {
                *value += col as i32;
            }
        });

        assert_eq!(matrix, Matrix::from([[1, 3, 5], [4, 6, 8],]));
    }
}
