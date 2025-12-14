use std::clone;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::ops::RangeInclusive;

use anyhow::{Result, anyhow};

#[derive(Debug)]
struct TaskInput {
    fresh_ranges: Vec<RangeInclusive<usize>>,
    ids: Vec<usize>,
}

impl TaskInput {
    fn from_file(file_name: &str) -> Result<Self> {
        let file = File::open(file_name)?;
        let reader = BufReader::new(file);

        let mut lines = reader.lines();
        let fresh_ranges: Vec<RangeInclusive<usize>> = lines
            .by_ref()
            .map_while(|line| {
                let line = line.ok()?;
                if line.trim().is_empty() {
                    return None;
                }
                let (l, r) = line.split_once('-')?;
                let l = l.trim().parse().ok()?;
                let r = r.trim().parse().ok()?;
                Some(l..=r)
            })
            .collect();

        if fresh_ranges.is_empty() {
            return Err(anyhow!("No ranges parsed"));
        }

        let ids: Vec<usize> = lines
            .map(|l| Ok(l?.trim().parse::<usize>()?))
            .collect::<Result<_>>()?;

        if ids.is_empty() {
            return Err(anyhow!("No ids parsed"));
        }

        Ok(TaskInput { fresh_ranges, ids })
    }
}

fn solve_p1(task: &TaskInput) -> usize {
    let mut multi_range = InclusiveRangeSet::new();
    for range in task.fresh_ranges.iter() {
        multi_range.add(*range.start(), *range.end());
        println!("{multi_range:?}");
    }

    task.ids
        .iter()
        .map(|id| (multi_range.contains(id)) as usize)
        .sum()
}

#[derive(Debug)]
struct InclusiveRangeSet {
    data: Vec<usize>,
}

impl InclusiveRangeSet {
    fn new() -> Self {
        InclusiveRangeSet { data: vec![] }
    }

    // TODO: insertions overhead, collecting changes and using .splice will be better
    fn add(&mut self, start: usize, stop: usize) {
        assert!(stop >= start);

        let start_idx = self.data.partition_point(|&v| v < start);
        let stop_idx = self.data.partition_point(|&v| v <= stop);

        if start_idx == self.data.len() {
            self.data.insert(self.data.len(), start);
            self.data.insert(self.data.len(), stop);

            return;
        }

        if stop_idx == 0 {
            self.data.insert(0, stop);
            self.data.insert(0, start);

            return;
        }

        if start_idx == stop_idx {
            if start_idx.is_multiple_of(2) {
                self.data.insert(start_idx, stop);
                self.data.insert(start_idx, start);
            }
            return;
        }

        self.data.drain(start_idx..stop_idx);

        if stop_idx.is_multiple_of(2) {
            self.data.insert(start_idx, stop);
        }
        if start_idx.is_multiple_of(2) {
            self.data.insert(start_idx, start);
        }
    }

    fn size(&self) -> usize {
        self.data.chunks(2).map(|c| c[1] - c[0] + 1).sum()
    }

    fn contains(&self, x: &usize) -> bool {
        let pos = self.data.partition_point(|v| v < x);

        !pos.is_multiple_of(2)
    }
}

fn solve_p2(task: &TaskInput) -> usize {
    let mut multi_range = InclusiveRangeSet::new();
    for range in task.fresh_ranges.iter() {
        multi_range.add(*range.start(), *range.end());
    }
    multi_range.size()
}

#[test]
fn test_p1() {
    let data = TaskInput::from_file("data/day_5.txt").unwrap();
    let res = solve_p1(&data);
    assert_eq!(res, 3);
}

#[test]
fn test_p1_task() {
    let data = TaskInput::from_file("data/day_5_task.txt").unwrap();
    let res = solve_p1(&data);
    assert_eq!(res, 681);
}

#[test]
fn test_p2() {
    let data = TaskInput::from_file("data/day_5.txt").unwrap();
    let res = solve_p2(&data);
    assert_eq!(res, 14);
}
#[test]
fn test_p2_task() {
    let data = TaskInput::from_file("data/day_5_task.txt").unwrap();
    let res = solve_p2(&data);
    assert_eq!(res, 348820208020395);
}

#[test]
fn test_multirange_add_right() {
    let mut multi_range = InclusiveRangeSet { data: vec![10, 14] };
    multi_range.add(16, 20);
    assert_eq!(multi_range.data, vec![10, 14, 16, 20]);
}

#[test]
fn test_multirange_add_left() {
    let mut multi_range = InclusiveRangeSet { data: vec![16, 20] };
    multi_range.add(10, 14);
    assert_eq!(multi_range.data, vec![10, 14, 16, 20]);
}
#[test]
fn test_multirange_add_inner() {
    let mut multi_range = InclusiveRangeSet {
        data: vec![10, 12, 19, 20],
    };
    multi_range.add(15, 17);
    assert_eq!(multi_range.data, vec![10, 12, 15, 17, 19, 20]);
}
#[test]
fn test_multirange_merge_1() {
    let mut multi_range = InclusiveRangeSet {
        data: vec![10, 14, 16, 20],
    };
    multi_range.add(12, 18);
    assert_eq!(multi_range.data, vec![10, 20]);
}
#[test]
fn test_multirange_merge_2() {
    let mut multi_range = InclusiveRangeSet {
        data: vec![10, 14, 16, 17, 20, 25],
    };
    multi_range.add(12, 21);
    assert_eq!(multi_range.data, vec![10, 25]);
}

#[test]
fn test_multirange_merge_3() {
    let mut multi_range = InclusiveRangeSet {
        data: vec![10, 14, 17, 20],
    };
    multi_range.add(12, 15);
    assert_eq!(multi_range.data, vec![10, 15, 17, 20]);
}

#[test]
fn test_multirange_merge_4() {
    let mut multi_range = InclusiveRangeSet {
        data: vec![10, 14, 17, 20],
    };
    multi_range.add(15, 18);
    assert_eq!(multi_range.data, vec![10, 14, 15, 20]);
}
#[test]
fn test_multirange_merge_5() {
    let mut multi_range = InclusiveRangeSet {
        data: vec![1, 3, 9, 12, 19, 21],
    };
    multi_range.add(1, 3);
    assert_eq!(multi_range.data, vec![1, 3, 9, 12, 19, 21]);
}
#[test]
fn test_multirange_merge_6() {
    let mut multi_range = InclusiveRangeSet {
        data: vec![1, 3, 9, 12, 19, 21],
    };
    multi_range.add(1, 9);
    assert_eq!(multi_range.data, vec![1, 12, 19, 21]);
}
#[test]
fn test_multirange_merge_7() {
    let mut multi_range = InclusiveRangeSet {
        data: vec![1, 3, 9, 12, 19, 21],
    };
    multi_range.add(1, 12);
    assert_eq!(multi_range.data, vec![1, 12, 19, 21]);
}
#[test]
fn test_multirange_merge_8() {
    let mut multi_range = InclusiveRangeSet {
        data: vec![1, 3, 9, 12, 19, 21],
    };
    multi_range.add(3, 3);
    assert_eq!(multi_range.data, vec![1, 3, 9, 12, 19, 21]);
}
#[test]
fn test_multirange_p1() {
    let mut multi_range = InclusiveRangeSet::new();
    let data = TaskInput::from_file("data/day_5.txt").unwrap();

    for range in data.fresh_ranges {
        multi_range.add(*range.start(), *range.end());
    }
    assert_eq!(multi_range.data, vec![3, 5, 10, 20]);
}

fn main() {
    let mut multi_range = InclusiveRangeSet::new();
    let data = TaskInput::from_file("data/day_5_task.txt").unwrap();

    for range in data.fresh_ranges {
        multi_range.add(*range.start(), *range.end());
    }

    // println!("{:?}", multi_range.size());
    //
    // let mut multi_range = MultiRange {
    //     data: vec![1, 3, 9, 12, 19, 21],
    // };
    // multi_range.add(1, 3);

    println!("{:?}", multi_range.size());
}
