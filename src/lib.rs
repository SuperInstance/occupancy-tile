//! Fine occupancy grid and a conservative coarse OR hull.
//!
//! Coarse occupied is the OR of fine children. Coarse empty is legal only
//! when every fine child is empty. Missing stays missing and distinct from
//! empty and occupied. Mean pooling is not the conservative hull.
//! A coarse OR hull is a conservative view, not a proof.
//!
//! ```
//! use occupancy_tile::{cell_index, occupy_positions, hull_or_checked, Cell};
//!
//! let grid = occupy_positions(&[(3.434, 2.275)]).unwrap();
//! let (cx, cy) = cell_index(3.434, 2.275);
//! assert_eq!(grid.get(cx, cy).unwrap(), Cell::Occupied);
//! let coarse = hull_or_checked(&grid, 2).unwrap();
//! assert_eq!(coarse.side(), 64);
//! ```

#![forbid(unsafe_code)]

mod cell;
mod error;
mod grid;
mod hull;
mod sha256;
mod tape;

pub use cell::{or_hull, Cell};
pub use error::OccupancyError;
pub use grid::{cell_index, occupy_positions, Grid, CELL_SIDE, FINE_SIDE, FIXED_SCALE};
pub use hull::{
    check_no_false_empty, coarse_mean, coarse_or, count_false_empty, count_false_empty_mean_half,
    hull_or_checked,
};
pub use sha256::{hex32, sha256};
pub use tape::{
    load_observe, measure_seed0, parse_observe, ObserveRec, ObserveTape, Seed0Measure, ENTITIES,
    OBSERVE_ENV, OBSERVE_SHA256, RECORD_BYTES, SEEDS, TAPE_RECORDS, TICKS,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_is_not_empty_or_occupied() {
        assert_ne!(Cell::Missing, Cell::Empty);
        assert_ne!(Cell::Missing, Cell::Occupied);
        assert_ne!(Cell::Empty, Cell::Occupied);
    }

    #[test]
    fn or_hull_occupied_if_any_child_occupied() {
        assert_eq!(
            or_hull(&[Cell::Empty, Cell::Occupied, Cell::Empty, Cell::Missing]),
            Cell::Occupied
        );
    }

    #[test]
    fn or_hull_empty_only_if_every_child_empty() {
        assert_eq!(or_hull(&[Cell::Empty, Cell::Empty]), Cell::Empty);
        assert_eq!(or_hull(&[Cell::Empty, Cell::Missing]), Cell::Missing);
        assert_eq!(or_hull(&[Cell::Missing, Cell::Missing]), Cell::Missing);
    }

    #[test]
    fn cell_index_matches_fixed_point_rule() {
        assert_eq!(cell_index(0.0, 0.0), (0, 0));
        // 256 world units is one cell: 256 * 65536 = 2^24.
        assert_eq!(cell_index(256.0, 256.0), (1, 1));
        assert_eq!(cell_index(32767.9, 32767.9), (127, 127));
        assert_eq!(cell_index(-1.0, -1.0), (0, 0));
    }

    #[test]
    fn false_empty_coarse_is_refused() {
        let mut fine = Grid::filled(4, Cell::Empty).unwrap();
        fine.set(1, 1, Cell::Occupied).unwrap();
        let coarse = Grid::filled(2, Cell::Empty).unwrap();
        let err = check_no_false_empty(&fine, &coarse, 2).unwrap_err();
        assert!(matches!(err, OccupancyError::FalseEmpty { .. }));
    }

    #[test]
    fn mean_half_can_hide_a_thin_occupied_child() {
        let mut fine = Grid::filled(4, Cell::Empty).unwrap();
        fine.set(0, 0, Cell::Occupied).unwrap();
        let or = hull_or_checked(&fine, 2).unwrap();
        assert_eq!(or.get(0, 0).unwrap(), Cell::Occupied);
        let mean_false = count_false_empty_mean_half(&fine, 2).unwrap();
        assert_eq!(mean_false, 1);
        let means = coarse_mean(&fine, 2).unwrap();
        assert!(means[0].unwrap() < 0.5);
    }
}
