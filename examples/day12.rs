use anyhow::{Error as AnyhowError, Result, anyhow};
use rayon::prelude::*;
use std::{
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    fs,
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Present {
    mask: [[bool; 3]; 3],
}

impl TryFrom<&str> for Present {
    type Error = AnyhowError;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let lines: Vec<&str> = value.split("\n").collect();

        let _label: usize = {
            let label = *lines.first().ok_or(anyhow!("not sufficient lines"))?;

            label
                .trim()
                .strip_suffix(":")
                .ok_or(anyhow!("failed to parse label"))?
                .parse()
        }?;

        let mut mask = [[false; 3]; 3];

        for (y, l) in lines.iter().skip(1).enumerate() {
            for (x, c) in l.chars().enumerate() {
                mask[y][x] = match c {
                    '#' => Ok(true),
                    '.' => Ok(false),
                    _ => Err(anyhow!("failed to parse mask `{c}` at {y}:{x}")),
                }?;
            }
        }

        Ok(Present { mask })
    }
}

#[derive(Debug)]
struct Tree {
    shape: (usize, usize),
    presents: Vec<usize>,
}

impl TryFrom<&str> for Tree {
    type Error = AnyhowError;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        let (size, presnts) = value
            .trim()
            .split_once(":")
            .ok_or(anyhow!("Failed to split by `:` `{value}`"))?;

        let shape: (usize, usize) = {
            let (y, x) = size
                .split_once("x")
                .ok_or(anyhow!("Failed to split by `x` {size}"))?;

            (y.parse()?, x.parse()?)
        };

        let presents: Vec<usize> = presnts
            .split_whitespace()
            .map(|v| {
                v.parse()
                    .map_err(|_| anyhow!("Falied to parse `{v}` to n presents"))
            })
            .collect::<Result<_>>()?;

        Ok(Self { shape, presents })
    }
}

struct PresentStorage {
    variants: Vec<Vec<Present>>,
}

impl PresentStorage {
    fn new() -> Self {
        Self { variants: vec![] }
    }

    fn push(&mut self, p: Present) {
        self.variants.push(p.all_variants().collect());
    }
}

fn from_file(path: &str) -> Result<(PresentStorage, Vec<Tree>)> {
    let content = fs::read_to_string(path)?;
    let blocks: Vec<&str> = content.split("\n\n").collect();

    let mut present_storage = PresentStorage::new();

    for block in blocks[..blocks.len() - 1].iter() {
        present_storage.push(Present::try_from(*block)?);
    }

    let trees: Vec<Tree> = blocks
        .last()
        .ok_or(anyhow!("not enough lines"))?
        .trim()
        .split("\n")
        .map(Tree::try_from)
        .collect::<Result<_>>()?;

    Ok((present_storage, trees))
}

impl Present {
    fn flip_h(&self) -> Present {
        let mut target_mask = [[false; 3]; 3];

        for (y, row) in self.mask.iter().enumerate() {
            for (x, cell) in row.iter().enumerate() {
                let new_y = y;
                let new_x = [2, 1, 0][x];
                target_mask[new_y][new_x] = *cell;
            }
        }

        Self { mask: target_mask }
    }
    fn rotate(&self) -> Present {
        let mut target_mask = [[false; 3]; 3];

        for (y, row) in self.mask.iter().enumerate() {
            for (x, cell) in row.iter().enumerate() {
                let new_y = x;
                let new_x = [2, 1, 0][y];
                target_mask[new_y][new_x] = *cell;
            }
        }

        Self { mask: target_mask }
    }

    fn all_variants(&self) -> impl Iterator<Item = Self> {
        let mut set = HashSet::new();

        let mut cur = self.clone();
        for _ in 0..4 {
            set.insert(cur.flip_h());
            let next = cur.rotate();
            set.insert(cur);
            cur = next;
        }

        set.into_iter()
    }

    fn area(&self) -> usize {
        self.mask.iter().flatten().filter(|&&b| b).count()
    }

    fn overlaps(&self, other: &Self, offset_y: i32, offset_x: i32) -> bool {
        for y in 0..3 {
            for x in 0..3 {
                if !self.mask[y][x] {
                    continue;
                }

                let oy = y as i32 - offset_y;
                let ox = x as i32 - offset_x;

                if !(0..3).contains(&oy) || !(0..3).contains(&ox) {
                    continue;
                }

                if other.mask[oy as usize][ox as usize] {
                    return true;
                }
            }
        }
        false
    }
}

#[test]
fn test_flip() {
    let p1 = Present {
        // label: 0,
        mask: [
            [true, false, false],
            [false, true, false],
            [false, false, true],
        ],
    };
    let p2 = Present {
        // label: 0,
        mask: [
            [false, false, true],
            [false, true, false],
            [true, false, false],
        ],
    };

    assert_eq!(p1.flip_h(), p2);
}
#[test]
fn test_rotate() {
    let p1 = Present {
        // label: 0,
        mask: [
            [true, true, false],
            [true, false, false],
            [false, true, false],
        ],
    };
    let p2 = Present {
        // label: 0,
        mask: [
            [false, true, true],
            [true, false, true],
            [false, false, false],
        ],
    };

    assert_eq!(p1.rotate(), p2);
}

struct Field<'a> {
    presents: Vec<((usize, usize), &'a Present)>,
    shape: (usize, usize),
}

impl<'a> Field<'a> {
    fn with_capacity(y_shape: usize, x_shape: usize, cap: usize) -> Self {
        Self {
            presents: Vec::with_capacity(cap),
            shape: (y_shape, x_shape),
        }
    }

    fn fit_by_bounds(&self, present: &Present, at_y: usize, at_x: usize) -> bool {
        for py in 0..3 {
            for px in 0..3 {
                if !present.mask[py][px] {
                    continue;
                }

                let fy = at_y + py;
                let fx = at_x + px;

                if fy >= self.shape.0 || fx >= self.shape.1 {
                    return false;
                }
            }
        }
        true
    }

    fn place(&mut self, present: &'a Present, at_y: usize, at_x: usize) -> bool {
        if !self.fit_by_bounds(present, at_y, at_x) {
            return false;
        }

        for ((y, x), p) in self.presents.iter() {
            let offset_y = at_y as i32 - *y as i32;
            let offset_x = at_x as i32 - *x as i32;

            if p.overlaps(present, offset_y, offset_x) {
                return false;
            }
        }
        self.presents.push(((at_y, at_x), present));

        true
    }

    fn solve_for(&mut self, counter: &mut Vec<usize>, presents: &'a PresentStorage) -> bool {
        let idx = match counter.iter().position(|&c| c > 0) {
            Some(i) => i,
            None => return true,
        };

        let cur_options = &presents.variants[idx];

        for y in 0..self.shape.0 {
            for x in 0..self.shape.1 {
                for obj in cur_options {
                    if self.place(obj, y, x) {
                        counter[idx] -= 1;

                        // println!("+{idx} at ({y},{x})");

                        let solved = self.solve_for(counter, presents);

                        if solved {
                            return true;
                        }
                        // println!("-{idx} at ({y},{x})");

                        counter[idx] += 1;
                        self.presents.pop();
                    }
                }
            }
        }

        false
    }

    fn solve_tree(tree: &Tree, presents: &'a PresentStorage) -> Option<Self> {
        let mut obj = Self::with_capacity(tree.shape.0, tree.shape.1, tree.presents.iter().sum());

        let required_area: usize = tree
            .presents
            .iter()
            .enumerate()
            .map(|(i, &p)| presents.variants[i][0].area() * p)
            .sum();

        if required_area > tree.shape.0 * tree.shape.1 {
            println!("{tree:?} err");
            return None;
        }

        let mut counter = tree.presents.clone();

        if obj.solve_for(&mut counter, presents) {
            println!("{tree:?} ok");
            Some(obj)
        } else {
            println!("{tree:?} err");
            None
        }
    }
}

fn main() {
    let (presents, trees) = from_file("data/day_12_task.txt").unwrap();

    let res = trees
        .iter()
        .par_bridge()
        .filter_map(|t| Field::solve_tree(t, &presents))
        .count();

    println!("{res}");

    // println!("{presents:?}");
    // println!("{trees:?}");
}
