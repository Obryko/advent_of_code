use crate::algebra::matrix::Matrix;
use crate::numeric::Tolerance;
use std::ops::Range;

pub fn solve_gaussian(
    matrix: &Matrix<f64>,
    variable_cols: usize,
    rhs_col: usize,
) -> Option<Vec<f64>> {
    let mut matrix = matrix.clone();

    solve_gaussian_in_place(&mut matrix, variable_cols, rhs_col, Tolerance::default())
}

pub fn solve_gaussian_in_place(
    matrix: &mut Matrix<f64>,
    variable_cols: usize,
    rhs_col: usize,
    tolerance: Tolerance,
) -> Option<Vec<f64>> {
    if !valid_system(matrix, variable_cols, rhs_col) {
        return None;
    }

    let rhs_scale = column_scale(matrix, rhs_col);

    let pivots = gaussian_elimination_with_tolerance(matrix, variable_cols, tolerance);

    if !matrix.iter_rows().flatten().all(|value| value.is_finite()) {
        return None;
    }

    if !is_consistent(matrix, pivots.len(), rhs_col, rhs_scale, tolerance) {
        return None;
    }

    back_substitution(matrix, &pivots, variable_cols, rhs_col)
}

pub fn gaussian_elimination(matrix: &mut Matrix<f64>, variable_cols: usize) -> Vec<(usize, usize)> {
    gaussian_elimination_with_tolerance(matrix, variable_cols, Tolerance::default())
}

pub fn gaussian_elimination_with_tolerance(
    matrix: &mut Matrix<f64>,
    variable_cols: usize,
    tolerance: Tolerance,
) -> Vec<(usize, usize)> {
    assert!(variable_cols <= matrix.cols());

    let scale = coefficient_scale(matrix, variable_cols);
    let epsilon = tolerance.threshold(scale);

    let mut pivot_row = 0;
    let mut pivots = Vec::new();

    for col in 0..variable_cols {
        if pivot_row == matrix.rows() {
            break;
        }

        let Some(pivot) = find_pivot(matrix, pivot_row, col, epsilon) else {
            continue;
        };

        matrix.swap_rows(pivot_row, pivot);
        eliminate_below(matrix, pivot_row, col);

        pivots.push((pivot_row, col));
        pivot_row += 1;
    }

    pivots
}

pub fn back_substitution(
    matrix: &Matrix<f64>,
    pivots: &[(usize, usize)],
    variable_cols: usize,
    rhs_col: usize,
) -> Option<Vec<f64>> {
    if !valid_system(matrix, variable_cols, rhs_col) || pivots.len() != variable_cols {
        return None;
    }

    let mut previous_row = None;

    for (expected_col, &(row, col)) in pivots.iter().enumerate() {
        if row >= matrix.rows()
            || col != expected_col
            || previous_row.is_some_and(|previous| row <= previous)
        {
            return None;
        }

        let pivot = matrix[(row, col)];

        if pivot == 0.0 || !pivot.is_finite() {
            return None;
        }

        previous_row = Some(row);
    }

    let mut solution = vec![0.0; variable_cols];

    for &(row, col) in pivots.iter().rev() {
        let pivot = matrix[(row, col)];
        let rhs = matrix[(row, rhs_col)];

        let sum = ((col + 1)..variable_cols)
            .map(|j| matrix[(row, j)] * solution[j])
            .sum::<f64>();

        let value = (rhs - sum) / pivot;

        if !value.is_finite() {
            return None;
        }

        solution[col] = value;
    }

    Some(solution)
}

pub(super) fn is_consistent(
    matrix: &Matrix<f64>,
    rank: usize,
    rhs_col: usize,
    rhs_scale: f64,
    tolerance: Tolerance,
) -> bool {
    (rank..matrix.rows()).all(|row| {
        let rhs = matrix[(row, rhs_col)];

        rhs.is_finite() && tolerance.is_zero(rhs, rhs_scale)
    })
}

pub(super) fn column_scale(matrix: &Matrix<f64>, col: usize) -> f64 {
    matrix
        .iter_col(col)
        .map(|value| value.abs())
        .fold(0.0, f64::max)
}

pub(super) fn valid_system(matrix: &Matrix<f64>, variable_cols: usize, rhs_col: usize) -> bool {
    variable_cols > 0
        && rhs_col >= variable_cols
        && rhs_col < matrix.cols()
        && matrix.iter_rows().flatten().all(|value| value.is_finite())
}

fn coefficient_scale(matrix: &Matrix<f64>, variable_cols: usize) -> f64 {
    matrix
        .iter_rows()
        .flat_map(|row| row[..variable_cols].iter())
        .map(|value| value.abs())
        .fold(0.0, f64::max)
}

fn find_pivot(matrix: &Matrix<f64>, start_row: usize, col: usize, epsilon: f64) -> Option<usize> {
    matrix
        .iter_col(col)
        .map(|cell| cell.abs())
        .enumerate()
        .skip(start_row)
        .rev()
        .filter(|&(_, value)| value.is_finite() && value > epsilon)
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(index, _)| index)
}

fn eliminate_below(matrix: &mut Matrix<f64>, pivot_row: usize, pivot_col: usize) {
    eliminate(matrix, pivot_row, pivot_col, (pivot_row + 1)..matrix.rows());
}

pub(super) fn eliminate(
    matrix: &mut Matrix<f64>,
    pivot_row: usize,
    pivot_col: usize,
    row_range: Range<usize>,
) {
    let pivot = matrix[(pivot_row, pivot_col)];
    for row in row_range {
        let cell = matrix[(row, pivot_col)];
        if cell == 0.0 {
            continue;
        }
        let factor = -cell / pivot;

        matrix.add_scaled_row(row, pivot_row, factor);
        matrix[(row, pivot_col)] = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_detect_inconsistent_system() {
        let matrix = Matrix::from([[1.0, 0.0, 3.0], [0.0, 1.0, 5.0], [0.0, 0.0, 7.0]]);

        assert!(!is_consistent(
            &matrix,
            2,
            2,
            column_scale(&matrix, 2),
            Tolerance::default(),
        ));
    }

    #[test]
    fn should_accept_redundant_equation() {
        let matrix = Matrix::from([[1.0, 0.0, 3.0], [0.0, 1.0, 5.0], [0.0, 0.0, 0.0]]);

        assert!(is_consistent(
            &matrix,
            2,
            2,
            column_scale(&matrix, 2),
            Tolerance::default(),
        ));
    }

    #[test]
    fn should_accept_underdetermined_system() {
        let matrix = Matrix::from([[1.0, 2.0, 3.0], [0.0, 0.0, 0.0]]);

        assert!(is_consistent(
            &matrix,
            1,
            2,
            column_scale(&matrix, 2),
            Tolerance::default(),
        ));
    }

    #[test]
    fn should_eliminate_below_pivot() {
        let mut matrix = Matrix::from([
            [2.0, 4.0, 2.0, 10.0],
            [6.0, 3.0, 1.0, 12.0],
            [4.0, 2.0, 3.0, 14.0],
        ]);

        eliminate_below(&mut matrix, 0, 0);

        assert_eq!(
            matrix,
            Matrix::from([
                [2.0, 4.0, 2.0, 10.0],
                [0.0, -9.0, -5.0, -18.0],
                [0.0, -6.0, -1.0, -6.0],
            ])
        );
    }

    #[test]
    fn should_not_modify_rows_above_pivot() {
        let mut matrix = Matrix::from([[1.0, 3.0, 2.0], [0.0, 2.0, 4.0], [0.0, 6.0, 8.0]]);

        eliminate_below(&mut matrix, 1, 1);

        assert_eq!(
            matrix,
            Matrix::from([[1.0, 3.0, 2.0], [0.0, 2.0, 4.0], [0.0, 0.0, -4.0],])
        );
    }

    #[test]
    fn should_skip_zero_elements() {
        let mut matrix = Matrix::from([[2.0, 3.0], [0.0, 5.0]]);

        let original = matrix.clone();

        eliminate_below(&mut matrix, 0, 0);

        assert_eq!(matrix, original);
    }

    #[test]
    fn should_handle_negative_pivot() {
        let mut matrix = Matrix::from([[-2.0, 4.0], [6.0, 8.0]]);

        eliminate_below(&mut matrix, 0, 0);

        assert_eq!(matrix, Matrix::from([[-2.0, 4.0], [0.0, 20.0],]));
    }

    #[test]
    fn should_handle_last_row_as_pivot() {
        let mut matrix = Matrix::from([[1.0, 2.0], [0.0, 3.0]]);

        let original = matrix.clone();

        eliminate_below(&mut matrix, 1, 1);

        assert_eq!(matrix, original);
    }

    #[test]
    fn should_handle_fractional_factor() {
        let mut matrix = Matrix::from([[3.0, 2.0], [1.0, 4.0]]);

        eliminate_below(&mut matrix, 0, 0);

        assert!(matrix[(1, 0)].abs() <= 1e-10);
        assert!((matrix[(1, 1)] - 10.0 / 3.0).abs() <= 1e-10);
    }

    #[test]
    fn should_reduce_matrix_to_echelon_form() {
        let mut matrix = Matrix::from([[2.0, 4.0, 10.0], [4.0, 2.0, 8.0]]);

        let pivots = gaussian_elimination(&mut matrix, 2);

        assert_eq!(pivots, vec![(0, 0), (1, 1)]);

        assert_eq!(matrix, Matrix::from([[4.0, 2.0, 8.0], [0.0, 3.0, 6.0],]));
    }

    #[test]
    fn should_skip_zero_column() {
        let mut matrix = Matrix::from([[0.0, 2.0, 4.0], [0.0, 4.0, 8.0]]);

        let pivots = gaussian_elimination(&mut matrix, 2);

        assert_eq!(pivots, vec![(0, 1)]);

        assert_eq!(matrix, Matrix::from([[0.0, 4.0, 8.0], [0.0, 0.0, 0.0],]));
    }

    #[test]
    fn should_not_use_rhs_as_pivot() {
        let mut matrix = Matrix::from([[0.0, 0.0, 5.0], [0.0, 0.0, 8.0]]);

        let pivots = gaussian_elimination(&mut matrix, 2);

        assert!(pivots.is_empty());
    }

    #[test]
    fn should_handle_underdetermined_system() {
        let mut matrix = Matrix::from([[1.0, 2.0, 3.0, 4.0], [0.0, 1.0, 2.0, 3.0]]);

        let pivots = gaussian_elimination(&mut matrix, 3);

        assert_eq!(pivots, vec![(0, 0), (1, 1)]);
    }

    #[test]
    fn should_handle_overdetermined_system() {
        let mut matrix = Matrix::from([[1.0, 2.0, 3.0], [2.0, 4.0, 6.0], [3.0, 6.0, 9.0]]);

        let pivots = gaussian_elimination(&mut matrix, 2);

        assert_eq!(pivots, vec![(0, 0)]);
    }

    #[test]
    fn should_solve_echelon_system() {
        let matrix = Matrix::from([[4.0, 2.0, 8.0], [0.0, 3.0, 6.0]]);

        let pivots = vec![(0, 0), (1, 1)];

        let result = back_substitution(&matrix, &pivots, 2, 2);

        assert_eq!(result, Some(vec![1.0, 2.0]));
    }

    #[test]
    fn should_solve_three_variables() {
        let matrix = Matrix::from([
            [3.0, 2.0, 5.0, 20.0],
            [0.0, 2.0, 1.0, 6.0],
            [0.0, 0.0, 4.0, 8.0],
        ]);

        let pivots = vec![(0, 0), (1, 1), (2, 2)];

        let result = back_substitution(&matrix, &pivots, 3, 3);

        assert_eq!(result, Some(vec![2.0, 2.0, 2.0]));
    }

    #[test]
    fn should_reject_underdetermined_system_back_substitution() {
        let matrix = Matrix::from([[1.0, 2.0, 3.0], [0.0, 0.0, 0.0]]);

        let pivots = vec![(0, 0)];

        assert_eq!(back_substitution(&matrix, &pivots, 2, 2), None);
    }

    #[test]
    fn should_reject_inconsistent_rank_deficient_system() {
        let matrix = Matrix::from([[1.0, 2.0, 3.0], [0.0, 0.0, 7.0]]);

        assert!(!is_consistent(
            &matrix,
            1,
            2,
            column_scale(&matrix, 2),
            Tolerance::default(),
        ));
    }

    #[test]
    fn should_find_largest_absolute_pivot() {
        let matrix = Matrix::from([[2.0, 1.0], [-5.0, 3.0], [3.0, 4.0]]);

        assert_eq!(find_pivot(&matrix, 0, 0, 1e-10), Some(1),);
    }

    #[test]
    fn should_ignore_previous_rows() {
        let matrix = Matrix::from([[10.0, 1.0], [2.0, 3.0], [4.0, 5.0]]);

        assert_eq!(find_pivot(&matrix, 1, 0, 1e-10), Some(2),);
    }

    #[test]
    fn should_return_none_for_zero_column() {
        let matrix = Matrix::from([[0.0, 1.0], [0.0, 2.0]]);

        assert_eq!(find_pivot(&matrix, 0, 0, 1e-10), None,);
    }

    #[test]
    fn should_ignore_near_zero_values() {
        let matrix = Matrix::from([[1e-14, 1.0], [-1e-15, 2.0]]);

        assert_eq!(find_pivot(&matrix, 0, 0, 1e-10), None,);
    }

    #[test]
    fn should_accept_small_pivot_with_relative_tolerance() {
        let matrix = Matrix::from([[1e-14, 1.0], [-1e-15, 2.0]]);

        let scale = coefficient_scale(&matrix, 1);
        let epsilon = Tolerance::default().threshold(scale);

        assert_eq!(find_pivot(&matrix, 0, 0, epsilon), Some(0),);
    }

    #[test]
    fn should_solve_gaussian() {
        let matrix = Matrix::from([[2.0, 1.0, 7.0], [6.0, 4.0, 22.0]]);

        let solution = solve_gaussian(&matrix, 2, 2).unwrap();

        assert!((solution[0] - 3.0).abs() <= 1e-10);
        assert!((solution[1] - 1.0).abs() <= 1e-10);
    }

    #[test]
    fn should_not_modify_original_matrix() {
        let matrix = Matrix::from([[2.0, 1.0, 7.0], [6.0, 4.0, 22.0]]);

        let original = matrix.clone();

        solve_gaussian(&matrix, 2, 2).unwrap();

        assert_eq!(matrix, original);
    }

    #[test]
    fn should_reject_inconsistent_system() {
        let matrix = Matrix::from([[1.0, 1.0, 2.0], [1.0, 1.0, 5.0]]);

        assert_eq!(solve_gaussian(&matrix, 2, 2), None);
    }

    #[test]
    fn should_reject_underdetermined_system() {
        let matrix = Matrix::from([[1.0, 1.0, 2.0], [2.0, 2.0, 4.0]]);

        assert_eq!(solve_gaussian(&matrix, 2, 2), None);
    }

    #[test]
    fn gaussian_should_solve_small_scale_system() {
        let matrix = Matrix::from([[1e-12, 1e-12]]);

        let solution = solve_gaussian(&matrix, 1, 1).unwrap();

        assert!((solution[0] - 1.0).abs() < 1e-10);
    }

    #[test]
    fn gaussian_should_reject_invalid_rhs() {
        let matrix = Matrix::from([[1.0, 2.0]]);

        assert!(solve_gaussian(&matrix, 1, 0).is_none());
        assert!(solve_gaussian(&matrix, 1, 2).is_none());
    }

    #[test]
    fn gaussian_should_reject_non_finite_input() {
        let matrix = Matrix::from([[f64::NAN, 1.0]]);

        assert!(solve_gaussian(&matrix, 1, 1).is_none());
    }

    #[test]
    fn gaussian_should_reject_inconsistent_system() {
        let matrix = Matrix::from([[1.0, 2.0], [1.0, 3.0]]);

        assert!(solve_gaussian(&matrix, 1, 1).is_none());
    }
}
