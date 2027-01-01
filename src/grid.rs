use crate::cell::Cell;
use crate::error::OccupancyError;

/// Fine grid side used for the spasim observe tape.
pub const FINE_SIDE: usize = 128;
/// World units on one fine cell side.
pub const CELL_SIDE: i64 = 256;
/// Fixed-point scale: `round(x * 65536)`.
pub const FIXED_SCALE: f64 = 65536.0;

/// Square occupancy grid, row-major, `y` outer, `x` inner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    side: usize,
    cells: Vec<Cell>,
}

impl Grid {
    /// New grid filled with `fill`.
    pub fn filled(side: usize, fill: Cell) -> Result<Self, OccupancyError> {
        if side == 0 {
            return Err(OccupancyError::BadGrid { side, factor: 0 });
        }
        Ok(Self {
            side,
            cells: vec![fill; side * side],
        })
    }

    /// Grid side.
    pub fn side(&self) -> usize {
        self.side
    }

    /// Cell count.
    pub fn len(&self) -> usize {
        self.cells.len()
    }

    /// True when the grid holds no cells.
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// Cells, row-major.
    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    fn offset(&self, x: usize, y: usize) -> Result<usize, OccupancyError> {
        if x >= self.side || y >= self.side {
            return Err(OccupancyError::IndexOutOfRange {
                index: y.saturating_mul(self.side).saturating_add(x),
                cells: self.cells.len(),
            });
        }
        Ok(y * self.side + x)
    }

    /// Read one cell.
    pub fn get(&self, x: usize, y: usize) -> Result<Cell, OccupancyError> {
        Ok(self.cells[self.offset(x, y)?])
    }

    /// Write one cell.
    pub fn set(&mut self, x: usize, y: usize, cell: Cell) -> Result<(), OccupancyError> {
        let i = self.offset(x, y)?;
        self.cells[i] = cell;
        Ok(())
    }

    /// Count cells equal to `want`.
    pub fn count(&self, want: Cell) -> usize {
        self.cells.iter().filter(|c| **c == want).count()
    }
}

/// Map a world coordinate to a fine cell index.
///
/// `xf = round(x * 65536) as i64`. `cx = min(xf >> 24, 127)` when `xf >= 0`.
/// Negative `xf` clamps to cell 0. The same rule applies to `y`.
pub fn cell_index(x: f64, y: f64) -> (usize, usize) {
    (axis_cell(x), axis_cell(y))
}

fn axis_cell(v: f64) -> usize {
    let xf = (v * FIXED_SCALE).round() as i64;
    if xf < 0 {
        0
    } else {
        ((xf >> 24) as usize).min(FINE_SIDE - 1)
    }
}

/// Mark every listed world position occupied on an otherwise empty fine grid.
pub fn occupy_positions(positions: &[(f64, f64)]) -> Result<Grid, OccupancyError> {
    let mut grid = Grid::filled(FINE_SIDE, Cell::Empty)?;
    for &(x, y) in positions {
        let (cx, cy) = cell_index(x, y);
        grid.set(cx, cy, Cell::Occupied)?;
    }
    Ok(grid)
}
