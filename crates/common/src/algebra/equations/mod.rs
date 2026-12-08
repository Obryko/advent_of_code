mod linear;
mod quadratic;
mod roots;

pub use linear::solve_linear;
pub use quadratic::{discriminant, solve_quadratic};
pub use roots::RealRoots;
