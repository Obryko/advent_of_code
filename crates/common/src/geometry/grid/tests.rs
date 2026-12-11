use super::*;

#[test]
fn should_return_new_grid() {
    let grid = Grid::new(10, 10, 0);
    assert_eq!(grid.width(), 10);
    assert_eq!(grid.height(), 10);
    assert_eq!(grid.len(), 100);
}

#[test]
fn should_not_contain_negative_coordinates() {
    let grid = Grid::new(10, 10, 0);

    assert!(!grid.contains(Point::new(-1, 0)));
    assert!(!grid.contains(Point::new(0, -1)));
    assert!(!grid.contains(Point::new(-1, -1)));
}

#[test]
fn should_contain_points_within_bounds() {
    let grid = Grid::new(10, 10, 0);

    assert!(grid.contains(Point::new(0, 0)));
    assert!(grid.contains(Point::new(9, 9)));

    assert!(!grid.contains(Point::new(10, 9)));
    assert!(!grid.contains(Point::new(9, 10)));
}

#[test]
fn should_check_if_grid_contains_point() {
    let grid = Grid::new(10, 10, 0);
    assert!(grid.contains(Point::new(5, 5)));
    assert!(!grid.contains(Point::new(10, 10)));
}

#[test]
fn should_get_value_at_point() {
    let grid = Grid::new(10, 10, 0);
    assert_eq!(grid.get(Point::new(5, 5)), Some(&0));
    assert_eq!(grid.get(Point::new(10, 10)), None);
}

#[test]
fn should_get_mut_value_at_point() {
    let mut grid = Grid::new(10, 10, 0);

    *grid.get_mut(Point::new(5, 5)).unwrap() = 42;

    assert_eq!(grid.get(Point::new(5, 5)), Some(&42));
}
#[test]
fn should_not_get_mut_value_at_point_out_of_bounds() {
    let mut grid = Grid::new(10, 10, 0);

    assert_eq!(grid.get_mut(Point::new(10, 10)), None);
}

#[test]
fn should_return_index_of_point() {
    let grid = Grid::new(10, 10, 0);
    assert_eq!(grid.cell_index(Point::new(5, 5)), Some(55));
    assert_eq!(grid.cell_index(Point::new(10, 10)), None);
}

#[test]
fn should_iterate_over_all_positions() {
    let grid = Grid::new(3, 2, 0);

    let positions = grid.positions().collect::<Vec<_>>();

    assert_eq!(
        positions,
        vec![
            Point::new(0, 0),
            Point::new(1, 0),
            Point::new(2, 0),
            Point::new(0, 1),
            Point::new(1, 1),
            Point::new(2, 1),
        ]
    );
}

#[test]
fn should_return_valid_neighbors4_for_corner() {
    let grid = Grid::new(3, 3, 0);

    let neighbors = grid.neighbors4(Point::origin()).collect::<Vec<_>>();

    assert_eq!(neighbors, vec![Point::new(1, 0), Point::new(0, 1),]);
}

#[test]
fn should_return_valid_neighbors4_for_center() {
    let grid = Grid::new(3, 3, 0);

    let neighbors = grid.neighbors4(Point::new(1, 1)).collect::<Vec<_>>();

    assert_eq!(
        neighbors,
        vec![
            Point::new(1, 0),
            Point::new(2, 1),
            Point::new(1, 2),
            Point::new(0, 1),
        ]
    );
}

#[test]
fn should_return_valid_neighbors8_for_corner() {
    let grid = Grid::new(3, 3, 0);
    let neighbors = grid.neighbors8(Point::origin()).collect::<Vec<_>>();
    assert_eq!(
        neighbors,
        vec![Point::new(1, 0), Point::new(1, 1), Point::new(0, 1),]
    );
}

#[test]
fn should_return_valid_neighbors8_for_center() {
    let grid = Grid::new(3, 3, 0);
    let neighbors = grid.neighbors8(Point::new(1, 1)).collect::<Vec<_>>();
    assert_eq!(
        neighbors,
        vec![
            Point::new(1, 0),
            Point::new(2, 0),
            Point::new(2, 1),
            Point::new(2, 2),
            Point::new(1, 2),
            Point::new(0, 2),
            Point::new(0, 1),
            Point::new(0, 0),
        ]
    );
}

#[test]
fn should_index_grid_by_point() {
    let grid = Grid::from([[1, 2], [3, 4]]);

    assert_eq!(grid[Point::new(0, 0)], 1);
    assert_eq!(grid[Point::new(1, 1)], 4);
}

#[test]
#[should_panic(expected = "is outside of grid")]
fn should_index_grid_by_point_out_of_bounds() {
    let grid = Grid::from([[1, 2], [3, 4]]);
    let _ = grid[Point::new(2, 2)];
}

#[test]
#[should_panic(expected = "is outside of grid")]
fn should_mutate_index_grid_by_point_out_of_bounds() {
    let mut grid = Grid::from([[1, 2], [3, 4]]);
    grid[Point::new(2, 2)] = 42;
}

#[test]
fn should_mutate_grid_by_point() {
    let mut grid = Grid::new(2, 2, 0);

    grid[Point::new(1, 0)] = 42;

    assert_eq!(grid[Point::new(1, 0)], 42);
}

#[test]
#[should_panic(expected = "Grid dimensions overflow")]
fn should_reject_overflowing_grid_dimensions() {
    let _ = Grid::new(usize::MAX, 2, 0u8);
}

#[test]
fn map_should_preserve_dimensions() {
    let grid = Grid::from([[1, 2, 3], [4, 5, 6]]);
    let mapped = grid.map(|value| value * 2);

    assert_eq!(mapped.width(), 3);
    assert_eq!(mapped.height(), 2);
    assert_eq!(mapped.len(), 6);
}

#[test]
fn map_should_preserve_row_major_order() {
    let grid = Grid::from([[1, 2, 3], [4, 5, 6]]);

    let mapped = grid.map(|value| value * 2);

    assert_eq!(mapped, Grid::from([[2, 4, 6], [8, 10, 12]]));
}

#[test]
fn map_should_change_element_type() {
    let grid = Grid::from([[1, 2], [3, 4]]);

    let mapped: Grid<bool> = grid.map(|value| value % 2 == 0);

    assert_eq!(mapped, Grid::from([[false, true], [false, true]]));
}

#[test]
fn map_should_support_empty_grid() {
    let grid = Grid::<i32>::default();
    let mapped = grid.map(|value| value.to_string());

    assert!(mapped.is_empty());
    assert_eq!(mapped.width(), 0);
    assert_eq!(mapped.height(), 0);
}
