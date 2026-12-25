use gol::{Grid, Random};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const ITERATIONS: usize = 100;
const LENGTH: usize = 40;
const BREADTH: usize = 40;
const LIVE_CELLS: usize = 800;

fn seed() -> u64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_secs(),
        Err(_) => 1,
    }
}

fn main() {
    let mut random = Random::new(seed());
    let mut grid = Grid::new(LENGTH, BREADTH).seed_random(LIVE_CELLS, &mut random);
    for iteration in 0..ITERATIONS {
        let next = grid.tick();
        if next == grid {
            println!("Stable after {} iterations", iteration);
            return;
        }
        grid = next;
        print!("\x1B[2J\x1B[H");
        println!("Iteration: {}", iteration);
        println!("{}", grid.serialise());
        thread::sleep(Duration::from_secs(1));
    }
}
