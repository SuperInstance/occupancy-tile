# occupancy-tile agent contract

## Call

```rust
cell_index(x, y) -> (usize, usize)
occupy_positions(positions) -> Result<Grid, OccupancyError>
coarse_or(fine, factor) -> Result<Grid, OccupancyError>
hull_or_checked(fine, factor) -> Result<Grid, OccupancyError>
check_no_false_empty(fine, coarse, factor) -> Result<(), OccupancyError>
count_false_empty_mean_half(fine, factor) -> Result<usize, OccupancyError>
load_observe(path) -> Result<ObserveTape, OccupancyError>
measure_seed0(tape) -> Result<Seed0Measure, OccupancyError>
```

- Fine grid side for the observe tape is 128.
- Coarse factor is 2 or 4 for the seed-0 measurement.
- `Cell::Missing` stays distinct from `Cell::Empty` and `Cell::Occupied`.

## Success

A hull record is a coarse `Grid`. Occupied coarse cells are the OR of fine children. Empty coarse cells have every fine child empty.

`Seed0Measure` names `occupied_fine`, `false_empty_or`, and `false_empty_mean_half`.

## Failure

A refused call returns one `OccupancyError` and no hull.

| Reason | When |
|---|---|
| `FalseEmpty` | A coarse empty cell has a fine occupied child. |
| `BadFactor` | Factor is below 2 or does not divide the side. |
| `TapeDigest` | Observe SHA-256 does not match. |
| `TapeLength` | Observe length is not 20736 * 40. |
| `TapeIndex` | Seed or tick is outside the tape. |

No silent repair. Missing is not rewritten as empty.

## Invariants

- Coarse occupied is the OR of fine children.
- Coarse empty is legal only if every fine child is empty.
- Missing stays missing.
- Mean pooling is not the conservative hull.
- OR false-empty on seed 0 of the observe tape is 0 when the cell rule matches.

## Out of scope

Demand-set construction, refine bookkeeping, GPU work, NVFP4, drawing, and proof.

## Does not prove

A coarse OR hull is a conservative view, not a proof.

A demand-set equality is not a t-minus policy by itself.

A successful hull does not prove:

- that the fine grid is a complete observation
- that a missing cell is empty
- that mean pooling would have kept the same occupied cells
- that the hull is a planner or reconstruction certificate
- that a later refine demand set is a t-minus policy
