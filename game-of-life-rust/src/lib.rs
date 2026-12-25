use std::fmt;

use rand::Rng;
use rand::seq::index;

#[cfg(test)]
mod tests;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Grid {
    length: usize,
    breadth: usize,
    cells: Vec<Vec<bool>>,
}

impl Grid {
    #[must_use]
    pub fn new(length: usize, breadth: usize) -> Self {
        Self {
            length,
            breadth,
            cells: vec![vec![false; breadth]; length],
        }
    }

    #[must_use]
    pub fn length(&self) -> usize {
        self.length
    }

    #[must_use]
    pub fn breadth(&self) -> usize {
        self.breadth
    }

    #[must_use]
    pub fn seed(mut self, alive: impl IntoIterator<Item = (usize, usize)>) -> Self {
        for (row, col) in alive {
            self.cells[row][col] = true;
        }
        self
    }

    #[must_use]
    pub fn seed_random<R: Rng + ?Sized>(mut self, count: usize, rng: &mut R) -> Self {
        let dead: Vec<usize> = (0..self.length * self.breadth)
            .filter(|&i| !self.cells[i / self.breadth][i % self.breadth])
            .collect();
        for pick in index::sample(rng, dead.len(), count.min(dead.len())) {
            let i = dead[pick];
            self.cells[i / self.breadth][i % self.breadth] = true;
        }
        self
    }

    #[must_use]
    pub fn is_alive(&self, row: usize, col: usize) -> bool {
        self.cells
            .get(row)
            .and_then(|cells| cells.get(col))
            .copied()
            .unwrap_or(false)
    }

    #[must_use]
    pub fn population(&self) -> usize {
        self.cells.iter().flatten().filter(|&&alive| alive).count()
    }

    fn live_neighbours(&self, row: usize, col: usize) -> usize {
        (row.saturating_sub(1)..=row + 1)
            .flat_map(|r| (col.saturating_sub(1)..=col + 1).map(move |c| (r, c)))
            .filter(|&(r, c)| (r, c) != (row, col) && self.is_alive(r, c))
            .count()
    }

    #[must_use]
    pub fn tick(&self) -> Self {
        let cells = self
            .cells
            .iter()
            .enumerate()
            .map(|(row, cells)| {
                cells
                    .iter()
                    .enumerate()
                    .map(|(col, &alive)| {
                        matches!((alive, self.live_neighbours(row, col)), (true, 2) | (_, 3))
                    })
                    .collect()
            })
            .collect();
        Self { cells, ..*self }
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "{}", "_".repeat(self.breadth + 2))?;
        for row in &self.cells {
            let line: String = row
                .iter()
                .map(|&alive| if alive { '*' } else { ' ' })
                .collect();
            writeln!(f, "|{line}|")?;
        }
        writeln!(f, "{}", "-".repeat(self.breadth + 2))
    }
}
