#[cfg(test)]
mod tests;

#[derive(Clone, PartialEq, Debug)]
pub struct Grid {
    length: usize,
    breadth: usize,
    cells: Vec<Vec<bool>>,
}

impl Grid {
    pub fn new(length: usize, breadth: usize) -> Grid {
        Grid {
            length,
            breadth,
            cells: vec![vec![false; breadth]; length],
        }
    }

    pub fn length(&self) -> usize {
        self.length
    }

    pub fn breadth(&self) -> usize {
        self.breadth
    }

    pub fn seed(mut self, alive: &[(usize, usize)]) -> Grid {
        for &(row, col) in alive {
            self.cells[row][col] = true;
        }
        self
    }

    pub fn seed_random(mut self, count: usize, random: &mut Random) -> Grid {
        let total = self.length * self.breadth;
        let mut remaining = count.min(total - self.population());
        while remaining > 0 {
            let index = random.next_below(total);
            let (row, col) = (index / self.breadth, index % self.breadth);
            if !self.cells[row][col] {
                self.cells[row][col] = true;
                remaining -= 1;
            }
        }
        self
    }

    pub fn is_alive(&self, row: usize, col: usize) -> bool {
        row < self.length && col < self.breadth && self.cells[row][col]
    }

    pub fn population(&self) -> usize {
        let mut count = 0;
        for row in &self.cells {
            for &alive in row {
                if alive {
                    count += 1;
                }
            }
        }
        count
    }

    fn live_neighbours(&self, row: usize, col: usize) -> usize {
        let mut count = 0;
        for r in row.saturating_sub(1)..=row + 1 {
            for c in col.saturating_sub(1)..=col + 1 {
                if !(r == row && c == col) && self.is_alive(r, c) {
                    count += 1;
                }
            }
        }
        count
    }

    pub fn tick(&self) -> Grid {
        let mut next = Grid::new(self.length, self.breadth);
        for row in 0..self.length {
            for col in 0..self.breadth {
                let neighbours = self.live_neighbours(row, col);
                next.cells[row][col] = neighbours == 3 || (neighbours == 2 && self.cells[row][col]);
            }
        }
        next
    }

    pub fn serialise(&self) -> String {
        let mut output = repeat('_', self.breadth + 2);
        for row in &self.cells {
            output.push_str("\n|");
            for &alive in row {
                output.push(if alive { '*' } else { ' ' });
            }
            output.push('|');
        }
        output.push('\n');
        output.push_str(&repeat('-', self.breadth + 2));
        output.push('\n');
        output
    }
}

fn repeat(ch: char, times: usize) -> String {
    let mut output = String::new();
    for _ in 0..times {
        output.push(ch);
    }
    output
}

pub struct Random {
    state: u64,
}

impl Random {
    pub fn new(seed: u64) -> Random {
        Random {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    pub fn next_below(&mut self, bound: usize) -> usize {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        (x % bound as u64) as usize
    }
}
