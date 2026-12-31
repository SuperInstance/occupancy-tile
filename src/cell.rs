/// One occupancy cell. Missing is distinct from empty and occupied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    /// The cell was not observed. It is not empty.
    Missing,
    /// The cell was observed and holds no entity.
    Empty,
    /// The cell was observed and holds at least one entity.
    Occupied,
}

impl Cell {
    /// True when this cell is occupied.
    pub fn is_occupied(self) -> bool {
        matches!(self, Cell::Occupied)
    }

    /// True when this cell is empty.
    pub fn is_empty(self) -> bool {
        matches!(self, Cell::Empty)
    }

    /// True when this cell is missing.
    pub fn is_missing(self) -> bool {
        matches!(self, Cell::Missing)
    }

    /// Occupied counts as 1. Empty counts as 0. Missing has no mean value.
    pub fn occupancy_bit(self) -> Option<u8> {
        match self {
            Cell::Occupied => Some(1),
            Cell::Empty => Some(0),
            Cell::Missing => None,
        }
    }
}

/// Conservative OR of child cells.
///
/// Occupied if any child is occupied. Empty only if every child is empty.
/// Otherwise missing. Mean pooling is not this hull.
pub fn or_hull(children: &[Cell]) -> Cell {
    if children.is_empty() {
        return Cell::Missing;
    }
    let mut any_occupied = false;
    let mut all_empty = true;
    for c in children {
        if c.is_occupied() {
            any_occupied = true;
        }
        if !c.is_empty() {
            all_empty = false;
        }
    }
    if any_occupied {
        Cell::Occupied
    } else if all_empty {
        Cell::Empty
    } else {
        Cell::Missing
    }
}
