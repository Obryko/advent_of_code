use crate::algebra::EPSILON;
use crate::algebra::gaussian::{eliminate, gaussian_elimination, is_consistent};
use crate::algebra::matrix::Matrix;

#[must_use]
pub fn solve_gauss_jordan(
    matrix: &Matrix<f64>,
    variable_cols: usize,
) -> Option<GaussJordanSolution> {
    let mut matrix = matrix.clone();
    let pivots = gauss_jordan_elimination(&mut matrix, variable_cols);
    if !(variable_cols..matrix.cols()).all(|rhs| is_consistent(&matrix, variable_cols, rhs)) {
        return None;
    }

    Some(GaussJordanSolution {
        matrix,
        pivots,
        variable_cols,
    })
}

pub struct GaussJordanSolution {
    matrix: Matrix<f64>,
    pivots: Vec<(usize, usize)>,
    variable_cols: usize,
}

impl GaussJordanSolution {
    #[must_use]
    pub fn resolve(&self, variable_col: usize, rhs_col: usize) -> Option<f64> {
        if variable_col >= self.variable_cols
            || rhs_col < self.variable_cols
            || rhs_col >= self.matrix.cols()
        {
            return None;
        }

        let &pivot = self.pivots.iter().find(|(_, col)| col == &variable_col)?;

        if !self
            .matrix
            .row(pivot.0)
            .iter()
            .enumerate()
            .take(self.variable_cols)
            .all(|(col, cell)| col == pivot.1 || cell.abs() <= EPSILON)
        {
            return None;
        }

        Some(self.matrix[(pivot.0, rhs_col)])
    }
}

pub fn gauss_jordan_elimination(
    matrix: &mut Matrix<f64>,
    variable_cols: usize,
) -> Vec<(usize, usize)> {
    let pivots = gaussian_elimination(matrix, variable_cols);
    for &pivot in pivots.iter().rev() {
        let pivot_val = matrix[pivot];
        matrix.divide_row(pivot.0, pivot_val);
        eliminate_above(matrix, pivot.0, pivot.1);
    }

    pivots
}

fn eliminate_above(matrix: &mut Matrix<f64>, pivot_row: usize, pivot_col: usize) {
    eliminate(matrix, pivot_row, pivot_col, 0..pivot_row);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn should_eliminate_above_pivot() {
        let mut matrix = Matrix::from([[2.0, 4.0, 10.0], [0.0, 2.0, 6.0]]);

        eliminate_above(&mut matrix, 1, 1);

        assert_eq!(matrix, Matrix::from([[2.0, 0.0, -2.0], [0.0, 2.0, 6.0],]));
    }

    #[test]
    fn should_not_modify_rows_below_pivot() {
        let mut matrix = Matrix::from([[2.0, 4.0, 10.0], [0.0, 2.0, 6.0], [0.0, 0.0, 8.0]]);

        eliminate_above(&mut matrix, 1, 1);

        assert_eq!(matrix.row(2), &[0.0, 0.0, 8.0]);
    }

    #[test]
    fn should_handle_first_row_as_pivot() {
        let mut matrix = Matrix::from([[2.0, 4.0], [0.0, 3.0]]);

        let original = matrix.clone();

        eliminate_above(&mut matrix, 0, 0);

        assert_eq!(matrix, original);
    }

    #[test]
    fn should_reduce_to_rref() {
        let mut matrix = Matrix::from([[2.0, 4.0, 10.0], [4.0, 2.0, 8.0]]);

        let pivots = gauss_jordan_elimination(&mut matrix, 2);

        assert_eq!(pivots, vec![(0, 0), (1, 1)]);

        assert_eq!(matrix, Matrix::from([[1.0, 0.0, 1.0], [0.0, 1.0, 2.0],]));
    }

    #[test]
    fn should_handle_underdetermined_system() {
        let mut matrix = Matrix::from([[1.0, 2.0, 3.0, 8.0], [0.0, 1.0, 2.0, 3.0]]);

        let pivots = gauss_jordan_elimination(&mut matrix, 3);

        assert_eq!(pivots, vec![(0, 0), (1, 1)]);

        assert_eq!(
            matrix,
            Matrix::from([[1.0, 0.0, -1.0, 2.0], [0.0, 1.0, 2.0, 3.0],])
        );
    }

    #[test]
    fn should_handle_multiple_rhs() {
        let mut matrix = Matrix::from([[2.0, 4.0, 10.0, 16.0], [4.0, 2.0, 8.0, 14.0]]);

        gauss_jordan_elimination(&mut matrix, 2);

        assert_eq!(
            matrix,
            Matrix::from([[1.0, 0.0, 1.0, 2.0], [0.0, 1.0, 2.0, 3.0],])
        );
    }

    #[test]
    fn should_resolve_independent_variable() {
        let matrix = Matrix::from([[1.0, 0.0, 0.0, 7.0], [0.0, 1.0, 2.0, 9.0]]);

        let solution = solve_gauss_jordan(&matrix, 3).unwrap();

        assert_eq!(solution.resolve(0, 3), Some(7.0));
    }

    #[test]
    fn should_not_resolve_dependent_variable() {
        let matrix = Matrix::from([[1.0, 0.0, 0.0, 7.0], [0.0, 1.0, 2.0, 9.0]]);

        let solution = solve_gauss_jordan(&matrix, 3).unwrap();

        assert_eq!(solution.resolve(1, 3), None);
    }

    #[test]
    fn should_not_resolve_free_variable() {
        let matrix = Matrix::from([[1.0, 0.0, 0.0, 7.0], [0.0, 1.0, 2.0, 9.0]]);

        let solution = solve_gauss_jordan(&matrix, 3).unwrap();

        assert_eq!(solution.resolve(2, 3), None);
    }

    #[test]
    fn should_resolve_variable_with_skipped_pivot_column() {
        let matrix = Matrix::from([[0.0, 1.0, 0.0, 5.0], [0.0, 0.0, 1.0, 7.0]]);

        let solution = solve_gauss_jordan(&matrix, 3).unwrap();

        assert_eq!(solution.resolve(0, 3), None);
        assert_eq!(solution.resolve(1, 3), Some(5.0));
        assert_eq!(solution.resolve(2, 3), Some(7.0));
    }

    #[test]
    fn should_solve_system() {
        let matrix = Matrix::from([[2.0, 4.0, 10.0], [4.0, 2.0, 8.0]]);

        let solution = solve_gauss_jordan(&matrix, 2).unwrap();

        assert_eq!(solution.resolve(0, 2), Some(1.0));
        assert_eq!(solution.resolve(1, 2), Some(2.0));
    }

    #[test]
    fn should_solve_multiple_rhs() {
        let matrix = Matrix::from([[2.0, 4.0, 10.0, 16.0], [4.0, 2.0, 8.0, 14.0]]);

        let solution = solve_gauss_jordan(&matrix, 2).unwrap();

        assert_eq!(solution.resolve(0, 2), Some(1.0));
        assert_eq!(solution.resolve(0, 3), Some(2.0));

        assert_eq!(solution.resolve(1, 2), Some(2.0));
        assert_eq!(solution.resolve(1, 3), Some(3.0));
    }

    #[test]
    fn should_reject_inconsistent_system() {
        let matrix = Matrix::from([[1.0, 1.0, 2.0], [1.0, 1.0, 5.0]]);

        assert!(solve_gauss_jordan(&matrix, 2).is_none());
    }

    #[test]
    fn should_reject_inconsistent_second_rhs() {
        let matrix = Matrix::from([[1.0, 1.0, 2.0, 4.0], [1.0, 1.0, 2.0, 8.0]]);

        assert!(solve_gauss_jordan(&matrix, 2).is_none());
    }

    #[test]
    fn should_not_modify_original_matrix() {
        let matrix = Matrix::from([[2.0, 4.0, 10.0], [4.0, 2.0, 8.0]]);

        let original = matrix.clone();

        solve_gauss_jordan(&matrix, 2).unwrap();

        assert_eq!(matrix, original);
    }

    #[test]
    fn should_accept_underdetermined_system() {
        let matrix = Matrix::from([[1.0, 1.0, 4.0], [2.0, 2.0, 8.0]]);

        let solution = solve_gauss_jordan(&matrix, 2).unwrap();

        assert_eq!(solution.resolve(0, 2), None);
        assert_eq!(solution.resolve(1, 2), None);
    }
}
