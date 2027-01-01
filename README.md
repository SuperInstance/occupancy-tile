# occupancy-tile

[Source](https://github.com/SuperInstance/occupancy-tile) · [API docs](https://docs.rs/occupancy-tile) · [crates.io](https://crates.io/crates/occupancy-tile)

`occupancy-tile` builds a fine occupancy grid and a coarse conservative OR hull. Coarse occupied is the OR of fine children. Coarse empty is legal only when every fine child is empty. Missing stays missing and distinct from empty and occupied.

Mean pooling is not the conservative hull. This crate can measure mean-half pooling as a contrast. A coarse OR hull is a conservative view, not a proof.

Library name: `occupancy_tile`.

## Install

```sh
cargo add occupancy-tile
```

To run the tests from a clone:

```sh
cargo test
```

## Level 1 — occupy one position

```rust
use occupancy_tile::{cell_index, occupy_positions, hull_or_checked, Cell};

let grid = occupy_positions(&[(3.434, 2.275)]).unwrap();
let (cx, cy) = cell_index(3.434, 2.275);
assert_eq!(grid.get(cx, cy).unwrap(), Cell::Occupied);
let coarse = hull_or_checked(&grid, 2).unwrap();
assert_eq!(coarse.side(), 64);
```

Cell index is fixed-point. `xf = round(x * 65536) as i64`. `cx = min(xf >> 24, 127)`. The same rule applies to `y`. The fine grid is 128. One cell side is 256 world units.

## Level 2 — hull rules

- Any occupied fine child makes the coarse cell occupied.
- Coarse empty requires every fine child empty.
- A mix of empty and missing, with no occupied child, stays missing.
- `check_no_false_empty` fails when a coarse empty cell has a fine occupied child.

## Level 3 — observe tape

The spasim observe tape is 20736 records of 40 bytes: `u64 t`, then `f64 x, y, vx, vy`, little-endian. Layout is seed-major, then tick, then 64 entities. Seed 0 is the first `81 * 64` records. Ticks are `0..=80`. SHA-256 is `02d13650a3bd5393a560970db3747b5033c93e7f68f4d7814ba8eae5650e4008`.

`measure_seed0` remasures occupied fine cells and false-empty counts at coarse factors 2 and 4.

## Level 4 — what a hull does not prove

A successful OR hull shows that no coarse empty cell hid a fine occupied child under this reduction. It does not show that the fine scene is complete, that a missing cell is empty, that mean pooling is conservative, or that the hull is a planner certificate.

Read [docs/guide.md](docs/guide.md) for the rules and [docs/agents.md](docs/agents.md) for the call contract.

## Related crates

- [`refine-demand`](https://crates.io/crates/refine-demand): refines only the tiles on an occupancy boundary
- [`tile-splat`](https://crates.io/crates/tile-splat): puts occupancy cells into a GPU tile shape

## License

MIT OR Apache-2.0.
