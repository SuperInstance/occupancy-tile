use crate::cell::{or_hull, Cell};
use crate::error::OccupancyError;
use crate::grid::Grid;

/// Coarse grid built by the conservative OR hull of fine children.
pub fn coarse_or(fine: &Grid, factor: usize) -> Result<Grid, OccupancyError> {
    check_factor(fine.side(), factor)?;
    let coarse_side = fine.side() / factor;
    let mut coarse = Grid::filled(coarse_side, Cell::Missing)?;
    for cy in 0..coarse_side {
        for cx in 0..coarse_side {
            let mut children = Vec::with_capacity(factor * factor);
            for dy in 0..factor {
                for dx in 0..factor {
                    children.push(fine.get(cx * factor + dx, cy * factor + dy)?);
                }
            }
            coarse.set(cx, cy, or_hull(&children))?;
        }
    }
    Ok(coarse)
}

/// Mean of occupied=1, empty=0 children. Missing children are skipped.
///
/// A coarse cell whose children are all missing has no mean. Mean pooling is
/// not the conservative hull. This function exists so a caller can measure
/// the contrast.
pub fn coarse_mean(fine: &Grid, factor: usize) -> Result<Vec<Option<f64>>, OccupancyError> {
    check_factor(fine.side(), factor)?;
    let coarse_side = fine.side() / factor;
    let mut out = vec![None; coarse_side * coarse_side];
    for cy in 0..coarse_side {
        for cx in 0..coarse_side {
            let mut sum = 0.0;
            let mut n = 0usize;
            for dy in 0..factor {
                for dx in 0..factor {
                    if let Some(bit) = fine
                        .get(cx * factor + dx, cy * factor + dy)?
                        .occupancy_bit()
                    {
                        sum += bit as f64;
                        n += 1;
                    }
                }
            }
            if n > 0 {
                out[cy * coarse_side + cx] = Some(sum / n as f64);
            }
        }
    }
    Ok(out)
}

/// Fail on any coarse empty cell that has a fine occupied child.
pub fn check_no_false_empty(
    fine: &Grid,
    coarse: &Grid,
    factor: usize,
) -> Result<(), OccupancyError> {
    check_factor(fine.side(), factor)?;
    if coarse.side() != fine.side() / factor {
        return Err(OccupancyError::ShapeMismatch);
    }
    for y in 0..fine.side() {
        for x in 0..fine.side() {
            if fine.get(x, y)?.is_occupied() {
                let cx = x / factor;
                let cy = y / factor;
                if coarse.get(cx, cy)?.is_empty() {
                    return Err(OccupancyError::FalseEmpty {
                        coarse_x: cx,
                        coarse_y: cy,
                        fine_x: x,
                        fine_y: y,
                    });
                }
            }
        }
    }
    Ok(())
}

/// Count fine occupied cells whose coarse parent is empty.
pub fn count_false_empty(
    fine: &Grid,
    coarse: &Grid,
    factor: usize,
) -> Result<usize, OccupancyError> {
    check_factor(fine.side(), factor)?;
    if coarse.side() != fine.side() / factor {
        return Err(OccupancyError::ShapeMismatch);
    }
    let mut n = 0usize;
    for y in 0..fine.side() {
        for x in 0..fine.side() {
            if fine.get(x, y)?.is_occupied() {
                let cx = x / factor;
                let cy = y / factor;
                if coarse.get(cx, cy)?.is_empty() {
                    n += 1;
                }
            }
        }
    }
    Ok(n)
}

/// Count fine occupied cells whose coarse mean is below `0.5`.
///
/// This is the mean-half contrast. It is not a conservative hull.
pub fn count_false_empty_mean_half(fine: &Grid, factor: usize) -> Result<usize, OccupancyError> {
    let means = coarse_mean(fine, factor)?;
    let coarse_side = fine.side() / factor;
    let mut n = 0usize;
    for y in 0..fine.side() {
        for x in 0..fine.side() {
            if fine.get(x, y)?.is_occupied() {
                let cx = x / factor;
                let cy = y / factor;
                match means[cy * coarse_side + cx] {
                    Some(m) if m < 0.5 => n += 1,
                    None => n += 1,
                    _ => {}
                }
            }
        }
    }
    Ok(n)
}

fn check_factor(side: usize, factor: usize) -> Result<(), OccupancyError> {
    if factor < 2 || side == 0 || side % factor != 0 {
        return Err(OccupancyError::BadFactor { factor });
    }
    Ok(())
}

/// Build the OR hull and refuse a false-empty coarse cell.
pub fn hull_or_checked(fine: &Grid, factor: usize) -> Result<Grid, OccupancyError> {
    let coarse = coarse_or(fine, factor)?;
    check_no_false_empty(fine, &coarse, factor)?;
    Ok(coarse)
}
