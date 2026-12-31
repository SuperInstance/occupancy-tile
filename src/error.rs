use std::fmt;

/// Named refusal. A refused call returns one reason and no hull record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OccupancyError {
    /// Grid side is 0 or is not divisible by the coarse factor.
    BadGrid { side: usize, factor: usize },
    /// Coarse factor is 0 or 1, or does not divide the fine side.
    BadFactor { factor: usize },
    /// A cell index is outside the grid.
    IndexOutOfRange { index: usize, cells: usize },
    /// Fine and coarse grids disagree on side or factor.
    ShapeMismatch,
    /// A coarse cell is empty while a fine child is occupied.
    FalseEmpty {
        coarse_x: usize,
        coarse_y: usize,
        fine_x: usize,
        fine_y: usize,
    },
    /// Observe tape bytes do not match the expected SHA-256.
    TapeDigest { got: String, expected: String },
    /// Observe tape length is not 20736 records of 40 bytes.
    TapeLength { bytes: usize },
    /// Observe tape could not be read.
    TapeIo { path: String },
    /// Seed or tick is outside the tape layout.
    TapeIndex { seed: usize, tick: u64 },
}

impl fmt::Display for OccupancyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OccupancyError::BadGrid { side, factor } => {
                write!(f, "grid side {side} is not usable with factor {factor}")
            }
            OccupancyError::BadFactor { factor } => {
                write!(f, "coarse factor {factor} is not a legal downsample")
            }
            OccupancyError::IndexOutOfRange { index, cells } => {
                write!(f, "cell index {index} is outside 0..{cells}")
            }
            OccupancyError::ShapeMismatch => write!(f, "fine and coarse grid shapes disagree"),
            OccupancyError::FalseEmpty {
                coarse_x,
                coarse_y,
                fine_x,
                fine_y,
            } => write!(
                f,
                "coarse empty cell ({coarse_x},{coarse_y}) has occupied fine child ({fine_x},{fine_y})"
            ),
            OccupancyError::TapeDigest { got, expected } => {
                write!(f, "observe tape sha256 {got} != {expected}")
            }
            OccupancyError::TapeLength { bytes } => {
                write!(f, "observe tape length {bytes} is not 20736 * 40")
            }
            OccupancyError::TapeIo { path } => write!(f, "could not read observe tape {path}"),
            OccupancyError::TapeIndex { seed, tick } => {
                write!(f, "seed {seed} tick {tick} is outside the observe tape")
            }
        }
    }
}

impl std::error::Error for OccupancyError {}
