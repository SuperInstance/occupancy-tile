# occupancy-tile guide

## Why a conservative hull exists

A coarse occupancy view is useful only when it cannot hide a fine occupied cell. Mean pooling can mark a coarse cell empty while one fine child is occupied. The OR hull keeps that child visible at the coarse level.

## Cell states

- `Occupied`: observed, at least one entity.
- `Empty`: observed, no entity.
- `Missing`: not observed. Missing is not empty and not occupied.

The observe-tape fine grid starts empty. Each entity marks its cell occupied. Unoccupied cells on that tape are empty because the tape names every entity. A later sensor that did not observe a cell must write `Missing`.

## Cell index

Fixed-point:

1. `xf = round(x * 65536) as i64`
2. if `xf < 0`, cell `0`
3. otherwise `cx = min(xf >> 24, 127)`

The same rule applies to `y`. Grid side is 128. Cell side is 256 world units. `256 * 65536 = 2^24`, so the shift recovers the cell.

## Coarse OR hull

For factor `k` that divides the fine side:

- coarse occupied if any of the `k * k` fine children is occupied
- coarse empty only if every fine child is empty
- otherwise coarse missing

`hull_or_checked` builds that hull and then runs `check_no_false_empty`. Any coarse empty cell with a fine occupied child is `FalseEmpty`.

## Mean pooling contrast

`coarse_mean` averages occupied=1 and empty=0, skipping missing children. `count_false_empty_mean_half` counts fine occupied cells whose coarse mean is below `0.5`. That count is a contrast. It is not the hull.

## Observe tape

Path on this workspace: the sitting observe tape named by `HOLO_OBSERVE`.

- SHA-256 `02d13650a3bd5393a560970db3747b5033c93e7f68f4d7814ba8eae5650e4008`
- 20736 records of 40 bytes
- record: little-endian `u64 t`, `f64 x`, `f64 y`, `f64 vx`, `f64 vy`
- layout: seed-major, then tick, then 64 entities
- seed 0 is the first `81 * 64` records
- ticks `0..=80`

`measure_seed0` walks seed 0, all 81 ticks, coarse factors 2 and 4.

## Refusals

| Reason | When |
|---|---|
| `BadGrid` | Side is 0. |
| `BadFactor` | Factor is below 2 or does not divide the side. |
| `IndexOutOfRange` | Cell coordinates are outside the grid. |
| `ShapeMismatch` | Coarse side is not fine side divided by factor. |
| `FalseEmpty` | Coarse empty cell has a fine occupied child. |
| `TapeDigest` | Observe bytes miss the expected SHA-256. |
| `TapeLength` | Observe length is not 20736 * 40. |
| `TapeIo` | Observe path could not be read. |
| `TapeIndex` | Seed or tick is outside the tape. |

## What this crate does not do

Demand-set refine, GPU occupancy grids, NVFP4 packing, drawing, and proof. A later crate may consume a hull. That hull would still be a conservative view.
