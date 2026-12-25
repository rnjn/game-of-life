use super::*;
use rand::SeedableRng;
use rand::rngs::StdRng;

fn seeded(length: usize, breadth: usize, alive: impl IntoIterator<Item = (usize, usize)>) -> Grid {
    Grid::new(length, breadth).seed(alive)
}

#[test]
fn creates_a_grid() {
    let grid = Grid::new(10, 10);
    assert_eq!(grid.length(), 10);
    assert_eq!(grid.breadth(), 10);
    assert_eq!(grid.population(), 0);
}

#[test]
fn seeds_the_grid() {
    let grid = seeded(10, 10, [(1, 2), (2, 3), (4, 4), (9, 8)]);
    assert!(grid.is_alive(1, 2));
    assert!(grid.is_alive(2, 3));
    assert!(grid.is_alive(4, 4));
    assert!(grid.is_alive(9, 8));
    assert_eq!(grid.population(), 4);
}

#[test]
fn cells_outside_the_grid_are_dead() {
    let grid = seeded(2, 2, [(0, 0), (0, 1), (1, 0), (1, 1)]);
    assert!(!grid.is_alive(2, 0));
    assert!(!grid.is_alive(0, 2));
}

#[test]
fn seeds_random_grid() {
    let grid = Grid::new(100, 100).seed_random(10, &mut StdRng::seed_from_u64(42));
    assert_eq!(grid.population(), 10);
}

#[test]
fn random_seeding_never_exceeds_the_grid() {
    let grid = Grid::new(2, 2).seed_random(10, &mut StdRng::seed_from_u64(7));
    assert_eq!(grid.population(), 4);
}

#[test]
fn random_seeding_keeps_existing_cells() {
    let grid = seeded(2, 2, [(0, 0)]).seed_random(2, &mut StdRng::seed_from_u64(1));
    assert!(grid.is_alive(0, 0));
    assert_eq!(grid.population(), 3);
}

#[test]
fn random_is_repeatable_for_a_seed() {
    let first = Grid::new(20, 20).seed_random(50, &mut StdRng::seed_from_u64(3));
    let second = Grid::new(20, 20).seed_random(50, &mut StdRng::seed_from_u64(3));
    assert_eq!(first, second);
}

#[test]
fn grid_equals() {
    assert_eq!(Grid::new(10, 10), Grid::new(10, 10));
    let alive = [(1, 2), (2, 3), (4, 4), (9, 8)];
    assert_eq!(seeded(10, 10, alive), seeded(10, 10, alive));
    assert_ne!(seeded(10, 10, alive), seeded(10, 10, [(1, 2)]));
    assert_ne!(Grid::new(10, 10), Grid::new(10, 9));
}

#[test]
fn clone_grid() {
    let grid = seeded(10, 10, [(1, 2), (2, 3), (4, 4), (9, 8)]);
    assert_eq!(grid.clone(), grid);
}

#[test]
fn all_dead_the_next_tick_if_only_2_alive() {
    let grid = seeded(10, 10, [(1, 2), (2, 3)]).tick();
    assert!(!grid.is_alive(1, 2));
    assert!(!grid.is_alive(2, 3));
}

#[test]
fn cell_stays_alive_with_2_neighbours() {
    let grid = seeded(10, 10, [(0, 0), (0, 1), (1, 1)]).tick();
    assert!(grid.is_alive(0, 0));
}

#[test]
fn cell_dies_if_it_has_more_than_3_neighbours() {
    let grid = seeded(10, 10, [(1, 4), (0, 3), (0, 4), (0, 5), (1, 5)]).tick();
    assert!(!grid.is_alive(1, 4));
}

#[test]
fn cell_does_not_come_alive_with_2_neighbours() {
    let grid = seeded(10, 10, [(0, 3), (0, 4)]).tick();
    assert!(!grid.is_alive(1, 4));
}

#[test]
fn cell_comes_alive_with_3_neighbours() {
    let grid = seeded(10, 10, [(0, 3), (0, 4), (0, 5)]).tick();
    assert!(grid.is_alive(1, 4));
}

#[test]
fn block_on_the_edge_is_still() {
    let grid = seeded(4, 8, [(3, 6), (2, 6), (2, 7)]).tick();
    let block = seeded(4, 8, [(3, 6), (3, 7), (2, 6), (2, 7)]);
    assert_eq!(grid, block);
    assert_eq!(block.tick(), block);
    assert_eq!(block.tick().tick(), block);
}

#[test]
fn blinker_oscillates() {
    let vertical = seeded(5, 5, [(1, 2), (2, 2), (3, 2)]);
    let horizontal = seeded(5, 5, [(2, 1), (2, 2), (2, 3)]);
    assert_eq!(vertical.tick(), horizontal);
    assert_eq!(horizontal.tick(), vertical);
    assert_eq!(vertical.tick().tick().tick(), horizontal);
}

#[test]
fn all_alive_is_dead_in_2_steps() {
    let alive = (0..5).flat_map(|row| (0..5).map(move |col| (row, col)));
    let grid = seeded(5, 5, alive).tick().tick();
    assert_eq!(grid, Grid::new(5, 5));
}

#[test]
fn displays_grid() {
    assert_eq!(
        Grid::new(1, 1).to_string(),
        "___
| |
---
"
    );
    assert_eq!(
        seeded(1, 1, [(0, 0)]).to_string(),
        "___
|*|
---
"
    );
    assert_eq!(
        seeded(2, 3, [(1, 2)]).to_string(),
        "_____
|   |
|  *|
-----
"
    );
}
