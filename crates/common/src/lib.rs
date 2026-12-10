extern crate core;

pub mod algebra;
pub mod csp;
pub mod graph;
pub mod intervals;
pub mod math;
pub mod search;

pub mod geometry;
pub mod numeric;

pub use geometry::{direction, grid, point, rectangle, vector};

pub use geometry::coordinates::ConversionError;
