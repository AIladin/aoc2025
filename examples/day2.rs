use anyhow::{Result, anyhow};
use std::fs;
use std::ops::RangeInclusive;

fn load_ranges(file_name: &str) -> Result<Vec<RangeInclusive<usize>>> {
    let content = fs::read_to_string(file_name)?;

    content
        .split(",")
        .map(|v| {
            let (l, r): (&str, &str) = v
                .split_once("-")
                .ok_or(anyhow!("Failed to parse range {:?}", v))?;

            Ok(l.parse()?..=r.trim_end().parse()?)
        })
        .collect()
}

fn check_p1(value: &usize) -> bool {
    let value = value.to_string();

    if !value.len().is_multiple_of(2) {
        return false;
    }

    let (l, r) = value.split_at(value.len() / 2);

    l == r
}
fn check_p2(value: &usize) -> bool {
    let value: Vec<char> = value.to_string().chars().collect();

    for chunk_size in (1..=value.len() / 2).rev() {
        let mut chunks = value.chunks(chunk_size);

        if let Some(first_chunk) = chunks.next() {
            if !chunks.any(|c| c != first_chunk) {
                return true;
            }
        } else {
            return false;
        }
    }

    false
}

#[test]
fn test_p1() {
    let ranges = load_ranges("data/day_2_1.txt").unwrap();
    let res: usize = ranges.into_iter().flatten().filter(check_p1).sum();

    assert_eq!(res, 1227775554);
}
#[test]
fn test_p2() {
    let ranges = load_ranges("data/day_2_1.txt").unwrap();
    let res: usize = ranges.into_iter().flatten().filter(check_p2).sum();

    assert_eq!(res, 4174379265);
}
#[test]
fn test_p2_task() {
    let ranges = load_ranges("data/day_2_1_task.txt").unwrap();
    let res: usize = ranges.into_iter().flatten().filter(check_p2).sum();

    assert_eq!(res, 30962646823);
}

fn main() {
    let ranges = load_ranges("data/day_2_1_task.txt").unwrap();

    let res: usize = ranges.into_iter().flatten().filter(check_p2).sum();

    println!("{:?}", res);
}
