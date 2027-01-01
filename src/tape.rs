use crate::error::OccupancyError;
use crate::grid::{occupy_positions, Grid};
use crate::sha256::{hex32, sha256};
use std::fs;
use std::path::Path;

/// Observe tape SHA-256.
pub const OBSERVE_SHA256: &str = "02d13650a3bd5393a560970db3747b5033c93e7f68f4d7814ba8eae5650e4008";
/// Environment variable that may name the sitting observe tape.
pub const OBSERVE_ENV: &str = "HOLO_OBSERVE";
/// Records on the observe tape.
pub const TAPE_RECORDS: usize = 20736;
/// Bytes per observe record.
pub const RECORD_BYTES: usize = 40;
/// Seeds on the tape.
pub const SEEDS: usize = 4;
/// Ticks per seed, `0..=80`.
pub const TICKS: usize = 81;
/// Entities per tick.
pub const ENTITIES: usize = 64;

/// One observe record. Little-endian `u64 t`, then `f64 x, y, vx, vy`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObserveRec {
    pub t: u64,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
}

/// Loaded observe tape.
#[derive(Clone, Debug)]
pub struct ObserveTape {
    records: Vec<ObserveRec>,
    digest: String,
}

impl ObserveTape {
    /// Records in seed-major, then tick, then 64 entities order.
    pub fn records(&self) -> &[ObserveRec] {
        &self.records
    }

    /// SHA-256 hex of the tape bytes.
    pub fn digest(&self) -> &str {
        &self.digest
    }

    /// Positions of one seed and tick.
    pub fn positions(&self, seed: usize, tick: u64) -> Result<Vec<(f64, f64)>, OccupancyError> {
        if seed >= SEEDS || tick >= TICKS as u64 {
            return Err(OccupancyError::TapeIndex { seed, tick });
        }
        let base = seed * TICKS * ENTITIES + (tick as usize) * ENTITIES;
        let mut out = Vec::with_capacity(ENTITIES);
        for e in 0..ENTITIES {
            let r = self.records[base + e];
            out.push((r.x, r.y));
        }
        Ok(out)
    }

    /// Fine occupancy of one seed and tick. Unoccupied cells are empty.
    pub fn fine_grid(&self, seed: usize, tick: u64) -> Result<Grid, OccupancyError> {
        occupy_positions(&self.positions(seed, tick)?)
    }
}

/// Load and check the observe tape.
pub fn load_observe(path: impl AsRef<Path>) -> Result<ObserveTape, OccupancyError> {
    let path = path.as_ref();
    let bytes = fs::read(path).map_err(|_| OccupancyError::TapeIo {
        path: path.display().to_string(),
    })?;
    parse_observe(&bytes)
}

/// Parse observe bytes. Checks length and SHA-256.
pub fn parse_observe(bytes: &[u8]) -> Result<ObserveTape, OccupancyError> {
    if bytes.len() != TAPE_RECORDS * RECORD_BYTES {
        return Err(OccupancyError::TapeLength { bytes: bytes.len() });
    }
    let digest = hex32(&sha256(bytes));
    if digest != OBSERVE_SHA256 {
        return Err(OccupancyError::TapeDigest {
            got: digest,
            expected: OBSERVE_SHA256.to_string(),
        });
    }
    let mut records = Vec::with_capacity(TAPE_RECORDS);
    for i in 0..TAPE_RECORDS {
        let o = i * RECORD_BYTES;
        let t = u64::from_le_bytes(bytes[o..o + 8].try_into().unwrap());
        let mut f = [0f64; 4];
        for (k, slot) in f.iter_mut().enumerate() {
            let b = o + 8 + k * 8;
            *slot = f64::from_bits(u64::from_le_bytes(bytes[b..b + 8].try_into().unwrap()));
        }
        records.push(ObserveRec {
            t,
            x: f[0],
            y: f[1],
            vx: f[2],
            vy: f[3],
        });
    }
    Ok(ObserveTape { records, digest })
}

/// Seed-0 measurement across all 81 ticks, coarse factors 2 and 4.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seed0Measure {
    pub occupied_fine: usize,
    pub false_empty_or: usize,
    pub false_empty_mean_half: usize,
}

/// Remeasure seed 0. OR false-empty must be counted; the caller asserts 0.
pub fn measure_seed0(tape: &ObserveTape) -> Result<Seed0Measure, OccupancyError> {
    let mut occupied_fine = 0usize;
    let mut false_empty_or = 0usize;
    let mut false_empty_mean_half = 0usize;
    for tick in 0..TICKS as u64 {
        let fine = tape.fine_grid(0, tick)?;
        occupied_fine += fine.count(crate::cell::Cell::Occupied);
        for factor in [2usize, 4usize] {
            let coarse = crate::hull::coarse_or(&fine, factor)?;
            false_empty_or += crate::hull::count_false_empty(&fine, &coarse, factor)?;
            false_empty_mean_half += crate::hull::count_false_empty_mean_half(&fine, factor)?;
        }
    }
    Ok(Seed0Measure {
        occupied_fine,
        false_empty_or,
        false_empty_mean_half,
    })
}
