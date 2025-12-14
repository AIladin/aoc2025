use anyhow::{Error as AnyhowError, Result, anyhow};

use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug)]
enum Turn {
    Left,
    Right,
}

#[derive(Debug)]
struct Command {
    turn: Turn,
    value: i32,
}

impl TryFrom<&str> for Command {
    type Error = AnyhowError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let (raw_turn, raw_value) = value.split_at(1);

        let parsed_value = raw_value.parse::<_>()?;

        match raw_turn {
            "L" => Ok(Command {
                turn: Turn::Left,
                value: parsed_value,
            }),
            "R" => Ok(Command {
                turn: Turn::Right,
                value: parsed_value,
            }),
            _ => Err(anyhow!("Invalid turn {}", raw_turn)),
        }
    }
}

fn load_commands(file_name: &str) -> Result<Vec<Command>> {
    let file = File::open(file_name)?;
    let reader = BufReader::new(file);

    reader
        .lines()
        .map(|l| Command::try_from(l?.as_str()))
        .collect()
}

fn compute_part1(commands: &[Command]) -> i32 {
    let mut dial_pointer = 50;
    let mut res = 0;

    for c in commands {
        match c {
            Command {
                turn: Turn::Left,
                value,
            } => {
                dial_pointer = (dial_pointer - value).rem_euclid(100);
            }
            Command {
                turn: Turn::Right,
                value,
            } => {
                dial_pointer = (dial_pointer + value).rem_euclid(100);
            }
        };

        if dial_pointer == 0 {
            res += 1;
        }
    }

    res
}

fn compute_part2(commands: &[Command]) -> i32 {
    let mut dial_pointer = 50;
    let mut res = 0;

    for c in commands {
        let n_loops = c.value / 100;
        res += n_loops;

        let normalized_value = c.value % 100;

        match c {
            Command {
                turn: Turn::Left,
                value: _,
            } => {
                if (normalized_value % 100 > dial_pointer) && dial_pointer != 0 {
                    res += 1;
                }

                dial_pointer = (dial_pointer - normalized_value).rem_euclid(100);
            }
            Command {
                turn: Turn::Right,
                value: _,
            } => {
                if normalized_value % 100 > (100 - dial_pointer) && dial_pointer != 0 {
                    res += 1;
                }

                dial_pointer = (dial_pointer + normalized_value).rem_euclid(100);
            }
        };

        if dial_pointer == 0 {
            res += 1;
        }
    }

    res
}

#[test]
fn test_case_p1() {
    let commands = load_commands("data/day_1_1_test.txt").unwrap();
    assert_eq!(compute_part1(&commands), 3)
}
#[test]
fn test_case_p2() {
    let commands = load_commands("data/day_1_1_test.txt").unwrap();
    assert_eq!(compute_part2(&commands), 6)
}

fn main() {
    let commands = load_commands("data/day_1_1_task.txt").unwrap();

    println!("{:?}", compute_part2(&commands));
}
