use anyhow::{Error as AnyhowError, Result, anyhow};
use regex::Regex;
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug)]
enum Operation {
    Addition,
    Multiplication,
}

fn parse_op_row(line: &str) -> Result<Vec<Operation>> {
    line.split_whitespace()
        .map(|token| match token {
            "*" => Ok(Operation::Multiplication),
            "+" => Ok(Operation::Addition),
            invalid => Err(anyhow!("Invalid operation `{invalid}`")),
        })
        .collect()
}

fn parse_numbers_row_p1(line: &str) -> Result<Vec<usize>> {
    line.split_whitespace()
        .map(|token| token.parse::<usize>().map_err(AnyhowError::from))
        .collect()
}

fn from_file_p1(file_name: &str) -> Result<usize> {
    let file = File::open(file_name)?;
    let reader = BufReader::new(file);

    let mut lines = reader.lines().peekable();

    let n_cols = parse_numbers_row_p1({
        if let Some(Ok(row)) = lines.by_ref().peek() {
            Ok(row)
        } else {
            Err(anyhow!("failed to parse err"))
        }?
    })?
    .len();

    let mut columns: Vec<Vec<usize>> = vec![vec![]; n_cols];

    let mut last_operations: Option<Vec<Operation>> = None;

    while let Some(Ok(row)) = lines.by_ref().peek() {
        if let Ok(numbers) = parse_numbers_row_p1(row) {
            for (i, num) in numbers.iter().enumerate() {
                columns[i].push(*num);
            }
            lines.next();
        } else if let Ok(operations) = parse_op_row(row) {
            last_operations = Some(operations);

            lines.next();
        }
    }

    let operations: Vec<Operation> = last_operations.ok_or(anyhow!("no operations found"))?;

    let res: usize = operations
        .into_iter()
        .zip(columns)
        .map(|(op, col)| match op {
            Operation::Addition => col.iter().sum(),
            Operation::Multiplication => col.iter().product::<usize>(),
        })
        .sum();

    Ok(res)
}

fn parse_op_row_2(line: &str) -> Result<(Vec<Operation>, Vec<usize>)> {
    let mut ops: Vec<Operation> = vec![];
    let mut pos: Vec<usize> = vec![];

    for (i, token) in line.chars().enumerate() {
        match token {
            '*' => {
                ops.push(Operation::Multiplication);
                pos.push(i);
            }
            '+' => {
                ops.push(Operation::Addition);
                pos.push(i);
            }
            _ => {}
        };
    }

    if ops.is_empty() {
        Err(anyhow!("No ops parsed"))
    } else {
        Ok((ops, pos))
    }
}

fn from_file_p2(file_name: &str) -> Result<usize> {
    let file = File::open(file_name)?;
    let reader = BufReader::new(file);

    let lines: Vec<String> = reader
        .lines()
        .map(|l| l.map_err(AnyhowError::from))
        .collect::<Result<_>>()?;

    let (ops, col_starts) = parse_op_row_2(lines.last().ok_or(anyhow!("Empty file"))?)?;

    let mut blocks: Vec<Vec<String>> = vec![vec![]; ops.len()];

    for i in 0..ops.len() {
        let left = col_starts[i];
        let right = if i == ops.len() - 1 {
            lines[0].len() + 1
        } else {
            col_starts[i + 1]
        };

        let n_nums = right - left - 1;

        blocks[i] = vec![String::new(); n_nums];
    }

    for line in lines[..lines.len() - 1].iter() {
        for (i, c) in line.chars().enumerate() {
            if c == ' ' {
                continue;
            }

            let pos = col_starts.partition_point(|&start| start <= i) - 1;

            let inner = i - col_starts[pos];

            blocks[pos][inner].push(c);
        }
    }

    let res: Result<usize> = blocks
        .iter()
        .zip(ops.iter())
        .map(|(block, op)| {
            block.iter().try_fold(
                match op {
                    Operation::Addition => 0,
                    Operation::Multiplication => 1,
                },
                |acc, s| {
                    let v = s.trim().parse::<usize>()?;

                    Ok(match op {
                        Operation::Addition => acc + v,
                        Operation::Multiplication => acc * v,
                    })
                },
            )
        })
        .sum();

    res
}

#[test]
fn test_p1() {
    let res = from_file_p1("data/day_6.txt").unwrap();
    assert_eq!(res, 4277556);
}
#[test]
fn test_p1_task() {
    let res = from_file_p1("data/day_6_task.txt").unwrap();
    assert_eq!(res, 6503327062445);
}
#[test]
fn test_p2() {
    let res = from_file_p2("data/day_6.txt").unwrap();
    assert_eq!(res, 3263827);
}
#[test]
fn test_p2_task() {
    let res = from_file_p2("data/day_6_task.txt").unwrap();
    assert_eq!(res, 9640641878593);
}

fn main() {
    let res = from_file_p2("data/day_6_task.txt").unwrap();

    println!("{res}");
}
