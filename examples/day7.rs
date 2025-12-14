use anyhow::{Error as AnyhowError, Result, anyhow};

use std::collections::VecDeque;
use std::fmt::Debug;
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(PartialEq, Eq)]
enum Cell {
    Free,
    Beam(usize),
    Splitter,
    Start,
}

struct Solver {
    field: Vec<Vec<Cell>>,
    shape: (usize, usize),
}

impl Debug for Solver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f)?;

        for row in self.field.iter() {
            for cell in row.iter() {
                let token = match cell {
                    Cell::Free => ".",
                    Cell::Start => "S",
                    Cell::Splitter => "^",
                    Cell::Beam(i) => &format!("{i}"),
                };

                write!(f, "{token}")?;
            }

            writeln!(f)?;
        }

        Ok(())
    }
}

impl Solver {
    fn from_file(path: &str) -> Result<Self> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);

        let field: Vec<Vec<Cell>> = reader
            .lines()
            .map(|l| -> Result<Vec<Cell>> {
                l?.chars()
                    .map(|c| -> Result<Cell> {
                        match c {
                            '.' => Ok(Cell::Free),
                            'S' => Ok(Cell::Start),
                            '^' => Ok(Cell::Splitter),
                            '|' => Ok(Cell::Beam(0)),
                            inv => Err(anyhow!("Invalid token `{inv}`")),
                        }
                    })
                    .collect()
            })
            .collect::<Result<_>>()?;

        let shape = (
            field.len(),
            field.first().ok_or(anyhow!("Empty filed"))?.len(),
        );

        Ok(Self { field, shape })
    }

    fn start_pos(&self) -> Result<(usize, usize)> {
        (0..self.shape.0)
            .flat_map(|y| (0..self.shape.1).map(move |x| (y, x)))
            .find(|&(y, x)| self.field[y][x] == Cell::Start)
            .ok_or(anyhow!("Failed to find start"))
    }

    fn fill_p2(&mut self) -> Result<usize> {
        for y in 1..self.shape.0 {
            for x in 0..self.shape.1 {
                if self.field[y][x] != Cell::Free {
                    continue;
                }

                let mut curr = 0;

                if let Cell::Beam(i) = self.field[y - 1][x] {
                    curr += i;
                }
                if let Cell::Start = self.field[y - 1][x] {
                    curr += 1;
                }

                if x > 0
                    && let Cell::Splitter = self.field[y][x - 1]
                    && let Cell::Beam(l) = self.field[y - 1][x - 1]
                {
                    curr += l;
                }

                if x < self.shape.1 - 1
                    && let Cell::Splitter = self.field[y][x + 1]
                    && let Cell::Beam(r) = self.field[y - 1][x + 1]
                {
                    curr += r;
                }

                if curr > 0 {
                    self.field[y][x] = Cell::Beam(curr);
                }

                // println!("{self:?}");
            }
        }

        Ok(self.field[self.shape.0 - 1]
            .iter()
            .map(|v| if let Cell::Beam(n) = &v { *n } else { 0 })
            .sum())
    }
    fn fill_p1(&mut self) -> Result<usize> {
        let mut res = 0_usize;
        let mut queue: VecDeque<(usize, usize)> = VecDeque::with_capacity(self.shape.1);
        queue.push_back(self.start_pos()?);

        while let Some((y, x)) = queue.pop_back() {
            // if y == self.shape.0 - 1 {
            //     res += 1
            // }

            match self.field[y][x] {
                Cell::Start => {
                    if y + 1 < self.shape.0 {
                        queue.push_back((y + 1, x));
                    }
                }

                Cell::Beam(_) => {
                    // if y + 1 < self.shape.0 {
                    //     queue.push_back((y + 1, x));
                    // }
                }
                Cell::Free => {
                    self.field[y][x] = Cell::Beam(0);
                    if y + 1 < self.shape.0 {
                        queue.push_back((y + 1, x));
                    }
                }

                Cell::Splitter => {
                    res += 1;
                    if x + 1 < self.shape.1 {
                        queue.push_back((y, x + 1));

                        if self.field[y][x + 1] == Cell::Free {}
                    }
                    if x > 0 {
                        queue.push_back((y, x - 1));

                        if self.field[y][x - 1] == Cell::Free {}
                    }
                }
            };

            // println!("{self:?}");
        }

        Ok(res)
    }
}

#[test]
fn test_p1() {
    let mut solver = Solver::from_file("data/day_7.txt").unwrap();

    let res = solver.fill_p1().unwrap();

    assert_eq!(21, res);
}
#[test]
fn test_p1_task() {
    let mut solver = Solver::from_file("data/day_7_task.txt").unwrap();

    let res = solver.fill_p1().unwrap();

    assert_eq!(1626, res);
}
#[test]
fn test_p2() {
    let mut solver = Solver::from_file("data/day_7.txt").unwrap();

    let res = solver.fill_p2().unwrap();

    assert_eq!(40, res);
}
// #[test]
// fn test_p2_task() {
//     let mut solver = Solver::from_file("data/day_7_task.txt").unwrap();

//     let res = solver.fill_p1().unwrap();

//     assert_eq!(1626, res);
// }

fn main() {
    let mut solver = Solver::from_file("data/day_7_task.txt").unwrap();

    let res = solver.fill_p2().unwrap();

    println!("{res}");
}
