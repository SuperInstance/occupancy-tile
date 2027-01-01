fn holo_observe() -> Option<std::path::PathBuf> {
    std::env::var_os("HOLO_OBSERVE").map(std::path::PathBuf::from)
}

use occupancy_tile::{
    hull_or_checked, load_observe, measure_seed0, Cell, OccupancyError, OBSERVE_SHA256, TICKS,
};

#[test]
fn observe_tape_digest_and_seed0_layout() {
    let Some(path) = holo_observe() else {
        eprintln!("skip: set HOLO_OBSERVE");
        return;
    };
    let tape = load_observe(&path).expect("observe tape");
    assert_eq!(tape.digest(), OBSERVE_SHA256);
    assert_eq!(tape.records().len(), 20736);
    let t0 = tape.positions(0, 0).unwrap();
    assert_eq!(t0.len(), 64);
    assert_eq!(tape.records()[0].t, 0);
    let last_seed0 = tape.positions(0, 80).unwrap();
    assert_eq!(last_seed0.len(), 64);
    assert!(matches!(
        tape.positions(0, 81),
        Err(OccupancyError::TapeIndex { .. })
    ));
}

#[test]
fn seed0_or_hull_false_empty_is_zero() {
    let Some(path) = holo_observe() else {
        eprintln!("skip: set HOLO_OBSERVE");
        return;
    };
    let tape = load_observe(&path).expect("observe tape");
    let m = measure_seed0(&tape).expect("measure");
    println!(
        "occupied_fine={} false_empty_or={} false_empty_mean_half={}",
        m.occupied_fine, m.false_empty_or, m.false_empty_mean_half
    );
    assert_eq!(m.false_empty_or, 0);
    assert_eq!(m.occupied_fine, 5176);
    assert_eq!(m.false_empty_mean_half, 10288);
}

#[test]
fn seed0_every_tick_or_hull_checks() {
    let Some(path) = holo_observe() else {
        eprintln!("skip: set HOLO_OBSERVE");
        return;
    };
    let tape = load_observe(&path).expect("observe tape");
    for tick in 0..TICKS as u64 {
        let fine = tape.fine_grid(0, tick).unwrap();
        for factor in [2usize, 4] {
            let coarse = hull_or_checked(&fine, factor).unwrap();
            assert_eq!(coarse.side(), 128 / factor);
        }
        assert_eq!(fine.count(Cell::Missing), 0);
    }
}

#[test]
fn tick0_occupied_count_is_64() {
    let Some(path) = holo_observe() else {
        eprintln!("skip: set HOLO_OBSERVE");
        return;
    };
    let tape = load_observe(&path).expect("observe tape");
    let fine = tape.fine_grid(0, 0).unwrap();
    assert_eq!(fine.count(Cell::Occupied), 64);
    assert_eq!(fine.count(Cell::Empty), 128 * 128 - 64);
}
