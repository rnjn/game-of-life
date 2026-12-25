use std::thread;
use std::time::Duration;

use gol::Grid;

const ITERATIONS: usize = 100;
const LENGTH: usize = 40;
const BREADTH: usize = 40;
const LIVE_CELLS: usize = 800;

fn main() {
    let mut grid = Grid::new(LENGTH, BREADTH).seed_random(LIVE_CELLS, &mut rand::rng());
    for iteration in 0..ITERATIONS {
        let next = grid.tick();
        if next == grid {
            println!("Stable after {iteration} iterations");
            return;
        }
        grid = next;
        print!("\x1B[2J\x1B[H");
        println!("Iteration: {iteration}");
        println!("{grid}");
        thread::sleep(Duration::from_secs(1));
    }
}
