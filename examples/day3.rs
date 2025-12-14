use std::fs::File;
use std::io::{BufRead, BufReader};

use anyhow::{Result, anyhow};

fn load_batteries(file_name: &str) -> Result<Vec<Vec<usize>>> {
    let file = File::open(file_name)?;
    let reader = BufReader::new(file);

    reader
        .lines()
        .map(|l| {
            l?.chars()
                .map(|c| {
                    c.to_digit(10)
                        .map(|c| c as usize)
                        .ok_or(anyhow!("Failed to parse digit"))
                })
                .collect()
        })
        .collect()
}

fn solve(battery: &[usize], seq_len: usize) -> usize {
    let mut seq = vec![0_usize; seq_len];

    for (i, cell) in battery.iter().enumerate() {
        let mut pos = seq.partition_point(|v| v >= cell);

        if pos == seq_len {
            // all greater
            continue;
        }

        let battery_capacity = battery.len() - i;
        let res_capacity = seq_len - pos;

        if let Some(offset) = res_capacity.checked_sub(battery_capacity) {
            pos += offset;
        }
        seq[pos] = *cell;
        seq[pos + 1..].fill(0);
    }

    seq.iter()
        .rev()
        .enumerate()
        .map(|(i, v)| v * 10_usize.pow(i as u32))
        .sum()
}

#[test]
fn test_p1() {
    let batteries = load_batteries("data/day_3.txt").unwrap();
    let res: usize = batteries.iter().map(|b| solve(b, 2)).sum();
    assert_eq!(res, 357);
}

#[test]
fn test_p1_task() {
    let batteries = load_batteries("data/day_3_task.txt").unwrap();
    let res: usize = batteries.iter().map(|b| solve(b, 2)).sum();
    assert_eq!(res, 16887);
}

#[test]
fn test_p2() {
    let batteries = load_batteries("data/day_3.txt").unwrap();
    let res: usize = batteries.iter().map(|b| solve(b, 12)).sum();
    assert_eq!(res, 3121910778619);
}
#[test]
fn test_p2_task() {
    let batteries = load_batteries("data/day_3_task.txt").unwrap();
    let res: usize = batteries.iter().map(|b| solve(b, 12)).sum();
    assert_eq!(res, 167302518850275);
}

fn main() {
    let batteries = load_batteries("data/day_3_task.txt").unwrap();

    let res: Vec<usize> = batteries.iter().map(|b| solve(b, 12)).collect();
    println!("{res:?}");

    println!("{:?}", res.iter().sum::<usize>());
}
