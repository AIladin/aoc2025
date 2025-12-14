use std::fs::File;
use std::io::{BufRead, BufReader};

use anyhow::{Result, anyhow};

#[derive(Debug, PartialEq, Eq)]
enum Cell {
    Empty,
    Filled,
}

struct Solver {
    grid: Vec<Vec<Cell>>,
    shape: (usize, usize),
}

impl Solver {
    fn load_grid(file_name: &str) -> Result<Self> {
        let file = File::open(file_name)?;
        let reader = BufReader::new(file);

        let grid: Result<Vec<Vec<Cell>>> = reader
            .lines()
            .map(|l| {
                l?.chars()
                    .map(|c| match c {
                        '.' => Ok(Cell::Empty),
                        '@' => Ok(Cell::Filled),
                        c => Err(anyhow!("Failed to parse char `{c:?}`")),
                    })
                    .collect()
            })
            .collect();

        let grid = grid?;

        let shape = {
            if let Some(row) = &grid.first() {
                Ok((grid.len(), row.len()))
            } else {
                Err(anyhow!("Empty grid"))
            }
        }?;

        Ok(Self { grid, shape })
    }

    fn display(&self) {
        for row in self.grid.iter() {
            for cell in row {
                print!(
                    "{}",
                    match cell {
                        Cell::Filled => "@",
                        Cell::Empty => ".",
                    }
                );
            }

            println!();
        }
    }

    fn iter_adj_coords(&self, y: usize, x: usize) -> impl Iterator<Item = (usize, usize)> {
        let y = y as i32;
        let x = x as i32;

        [-1, 0, 1].iter().flat_map(move |&j| {
            [-1, 0, 1].iter().filter_map(move |&i| {
                let new_y = y + j;
                let new_x = x + i;

                if new_x >= 0
                    && new_x < self.shape.1 as i32
                    && new_y >= 0
                    && new_y < self.shape.0 as i32
                {
                    Some((new_y as usize, new_x as usize))
                } else {
                    None
                }
            })
        })
    }

    fn try_remove_cell(&mut self, y: usize, x: usize, do_remove: bool) -> bool {
        if self.grid[y][x] != Cell::Filled {
            return false;
        }

        let n_adj: i32 = self
            .iter_adj_coords(y, x)
            .map(|(y_adj, x_adj)| (self.grid[y_adj][x_adj] == Cell::Filled) as i32)
            .sum();

        if n_adj <= 4 {
            if do_remove {
                self.grid[y][x] = Cell::Empty;
            }
            true
        } else {
            false
        }
    }

    pub fn solve_p1(&mut self, do_remove: bool) -> i32 {
        let mut res = 0;

        for y in 0..self.shape.0 {
            for x in 0..self.shape.1 {
                res += self.try_remove_cell(y, x, do_remove) as i32;
            }
        }
        res
    }
    pub fn solve_p2(&mut self) -> i32 {
        let mut res = 0;

        while let removed_in_step = self.solve_p1(true)
            && removed_in_step > 0
        {
            res += removed_in_step
        }
        res
    }
}

#[test]
fn test_p1() {
    let mut solver = Solver::load_grid("data/day_4.txt").unwrap();
    assert_eq!(solver.solve_p1(false), 13);
}
#[test]
fn test_p1_task() {
    let mut solver = Solver::load_grid("data/day_4_task.txt").unwrap();
    assert_eq!(solver.solve_p1(false), 1604);
}

#[test]
fn test_p2() {
    let mut solver = Solver::load_grid("data/day_4.txt").unwrap();
    assert_eq!(solver.solve_p2(), 43);
}

#[test]
fn test_p2_task() {
    let mut solver = Solver::load_grid("data/day_4_task.txt").unwrap();
    assert_eq!(solver.solve_p2(), 9397);
}

fn main() {
    let mut solver = Solver::load_grid("data/day_4_task.txt").unwrap();

    println!("{:?}", solver.solve_p2());
}
