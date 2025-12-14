use anyhow::{Error as AnyhowError, Result, anyhow};

use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};

type NUMERIC = i64;

#[derive(Debug, PartialEq, Eq, Hash, Copy, Clone)]
struct JuncBox {
    x: NUMERIC,
    y: NUMERIC,
    z: NUMERIC,
}

impl TryFrom<&str> for JuncBox {
    type Error = AnyhowError;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let mut num_iter = value.split(',').map(|v| v.parse::<_>());

        Ok(Self {
            x: num_iter
                .next()
                .ok_or(anyhow!("not enough values to form 3d point"))??,
            y: num_iter
                .next()
                .ok_or(anyhow!("not enough values to form 3d point"))??,
            z: num_iter
                .next()
                .ok_or(anyhow!("not enough values to form 3d point"))??,
        })
    }
}

impl JuncBox {
    fn dist(&self, other: &JuncBox) -> NUMERIC {
        let x = self.x.checked_sub(other.x).unwrap().checked_pow(2).unwrap();
        let y = self.y.checked_sub(other.y).unwrap().checked_pow(2).unwrap();
        let z = self.z.checked_sub(other.z).unwrap().checked_pow(2).unwrap();

        x.checked_add(y).unwrap().checked_add(z).unwrap()
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Circut<'a> {
    boxes: HashSet<&'a JuncBox>,
}

impl<'a> Circut<'a> {
    fn new(jb: &'a JuncBox) -> Self {
        let mut set = HashSet::new();
        set.insert(jb);

        Self { boxes: set }
    }

    fn dist(&self, other: &Circut) -> NUMERIC {
        self.boxes
            .iter()
            .flat_map(|b1| other.boxes.iter().map(|b2| b1.dist(b2)))
            .min()
            .unwrap_or(NUMERIC::MAX)
    }

    fn len(&self) -> usize {
        self.boxes.len()
    }

    fn contains(&self, b: &JuncBox) -> bool {
        self.boxes.contains(b)
    }
}

fn read_flie(path: &str) -> Result<Vec<JuncBox>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    reader
        .lines()
        .map(|l| JuncBox::try_from(l?.as_str()))
        .collect()
}

fn solve_p1(boxes: &[JuncBox], steps: usize) -> Result<i64> {
    let mut circuts: Vec<_> = boxes.iter().map(Circut::new).collect();

    let mut res = 0;

    let mut ordered_by_dist: Vec<_> = boxes
        .iter()
        .enumerate()
        .flat_map(|(i, b1)| boxes[i + 1..].iter().map(move |b2| (b1, b2)))
        .map(|(b1, b2)| ((b1, b2), b1.dist(b2)))
        .collect();

    ordered_by_dist.sort_by_key(|v| v.1);

    for ((b1, b2), _) in ordered_by_dist.into_iter() {
        // println!("{b1:?} {b2:?}");

        let i = (0..circuts.len())
            .find(|&i| circuts[i].contains(b1))
            .ok_or(anyhow!("failed to find cicrut"))?;

        let j = (0..circuts.len())
            .find(|&i| circuts[i].contains(b2))
            .ok_or(anyhow!("failed to find cicrut"))?;

        if i != j {
            let c2: Vec<_> = circuts[j].boxes.iter().cloned().collect();
            circuts[i].boxes.extend(c2.iter());
            circuts.remove(j);
        }

        if circuts.len() == 1 {
            res = b1.x * b2.x;
            break;
        }
        // for c in circuts.iter() {
        //     println!("{c:?} {}", c.len());
        // }
        // println!();
    }

    // for _ in 0..steps {

    // let (i, j) = (0..circuts.len())
    //     .flat_map(|i| {
    //         (0..circuts.len()).filter_map(move |j| if i != j { Some((i, j)) } else { None })
    //     })
    //     .min_by_key(|&(i, j)| circuts[i].dist(&circuts[j]))
    //     .ok_or(anyhow!("not enough circuts"))?;

    // {
    //     let c2 = circuts.remove(j);
    //     circuts[i].boxes.extend(c2.boxes.iter());
    // }
    //
    Ok(res)

    // circuts.sort_by_key(|x| -(x.len() as i64));

    // Ok(circuts.iter().take(3).map(|v| v.len()).product())
}

#[test]
fn test_p1() {
    let boxes = read_flie("data/day_8.txt").unwrap();
    let res = solve_p1(&boxes, 10).unwrap();

    assert_eq!(res, 40);
}
#[test]
fn test_p1_k() {
    let boxes = read_flie("data/day_8_k.txt").unwrap();
    let res = solve_p1(&boxes, 1000).unwrap();

    assert_eq!(res, 72150);
}

fn main() {
    let boxes = read_flie("data/day_8_task.txt").unwrap();

    let res = solve_p1(&boxes, 1000).unwrap();

    println!("{res:?}");
}
