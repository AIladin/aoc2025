use anyhow::{Error as AnyhowError, Result, anyhow};

use std::f64;
use std::fs::File;
use std::io::{BufRead, BufReader};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Point {
    x: i64,
    y: i64,
}

impl TryFrom<&str> for Point {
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
        })
    }
}

impl Point {
    fn area(&self, other: &Point) -> i64 {
        let a = self
            .x
            .max(other.x)
            .checked_sub(self.x.min(other.x))
            .unwrap()
            + 1;
        let b = self
            .y
            .max(other.y)
            .checked_sub(self.y.min(other.y))
            .unwrap()
            + 1;

        a.checked_mul(b).unwrap()
    }
}

fn read_flie(path: &str) -> Result<Vec<Point>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    reader
        .lines()
        .map(|l| Point::try_from(l?.as_str()))
        .collect()
}

fn solve_p1(points: &[Point]) -> Result<i64> {
    points
        .iter()
        .enumerate()
        .flat_map(|(i, p1)| points[i + 1..].iter().map(move |p2| (p1, p2)))
        .map(|(p1, p2)| p1.area(p2))
        .max()
        .ok_or(anyhow!("Not enough points"))
}

#[derive(Debug)]
struct Edge {
    p1: Point,
    p2: Point,
}

impl Edge {
    fn min_x(&self) -> i64 {
        self.p1.x.min(self.p2.x)
    }
    fn min_y(&self) -> i64 {
        self.p1.y.min(self.p2.y)
    }
    fn max_x(&self) -> i64 {
        self.p1.x.max(self.p2.x)
    }
    fn max_y(&self) -> i64 {
        self.p1.y.max(self.p2.y)
    }

    fn cross_intersect(&self, other: &Edge) -> bool {
        ((self.p1.x == self.p2.x && other.p1.y == other.p2.y)
            && (other.min_x() < self.p1.x && self.p1.x < other.max_x())
            && (self.min_y() < other.p1.y && other.p1.y < self.max_y()))
            || (self.p1.y == self.p2.y
                && other.p1.x == other.p2.x
                && (other.min_y() < self.p1.y && self.p1.y < other.max_y())
                && (self.min_x() < other.p1.x && other.p1.x < self.max_x()))
    }

    // fn overlap(&self, other: &Edge) -> bool {
    //     ((self.p1.x == self.p2.x && other.p1.x == other.p2.x && self.p1.x == other.p2.x)
    //         && ((self.min_y() < other.p1.y && other.p1.y < self.max_y())
    //             || (self.min_y() < other.p2.y && other.p2.y < self.max_y())
    //             || (other.min_y() < self.p1.y && self.p1.y < other.max_y())
    //             || (other.min_y() < self.p2.y && self.p2.y < other.max_y())))
    //         || ((self.p1.y == self.p2.y && other.p1.y == other.p2.y && self.p1.y == other.p2.y)
    //             && ((self.min_x() < other.p1.x && other.p1.x < self.max_x())
    //                 || (self.min_x() < other.p2.x && other.p2.x < self.max_x())
    //                 || (other.min_x() < self.p1.x && self.p1.x < other.max_x())
    //                 || (other.min_x() < self.p2.x && self.p2.x < other.max_x())))
    // }
    //

    fn overlap_out_point(&self, other: &Edge) -> Option<Point> {
        if self.p1.x == self.p2.x && other.p1.x == other.p2.x && self.p1.x == other.p2.x {
            if self.p1.y < other.min_y() || self.p1.y > other.max_y() {
                Some(self.p1)
            } else if self.p2.y < other.min_y() || self.p2.y > other.max_y() {
                Some(self.p2)
            } else {
                None
            }
        } else if self.p1.y == self.p2.y && other.p1.y == other.p2.y && self.p1.y == other.p2.y {
            if self.p1.x < other.min_x() || self.p1.x > other.max_x() {
                Some(self.p1)
            } else if self.p2.x < other.min_x() || self.p2.x > other.max_x() {
                Some(self.p2)
            } else {
                None
            }
        } else {
            None
        }
    }
}

#[derive(Debug)]
struct Rectange {
    p1: Point,
    p2: Point,
}

impl Rectange {
    fn edges(&self) -> [Edge; 4] {
        let p3 = Point {
            x: self.p1.x,
            y: self.p2.y,
        };
        let p4 = Point {
            x: self.p2.x,
            y: self.p1.y,
        };
        let mut points = [self.p1, self.p2, p3, p4];
        points.sort();
        //         println!("{points:?}");

        [
            Edge {
                p1: points[0],
                p2: points[1],
            },
            Edge {
                p1: points[1],
                p2: points[3],
            },
            Edge {
                p1: points[3],
                p2: points[2],
            },
            Edge {
                p1: points[2],
                p2: points[0],
            },
        ]
    }

    fn is_inside(&self, boundary: &[Edge]) -> bool {
        //         println!("{self:?} {}", self.area());

        boundary
            .iter()
            .flat_map(|e1| self.edges().map(|e2| (e1, e2)))
            .all(|(e1, e2)| {
                let intersects = e1.cross_intersect(&e2);

                let out_point_outside = {
                    if let Some(p) = e2.overlap_out_point(e1) {
                        !point_inside_boundary(boundary, &p)
                    } else {
                        false
                    }
                };

                //                 println!("{e1:?} {e2:?} {intersects} {out_point_outside}");

                !intersects && !out_point_outside
            })
        // .all( {
        //     let intersects = e1.cross_intersect(&e2);

        //         //     println!("{e1:?} {e2:?} {intersects}");

        //     !intersects
        // })
    }

    fn area(&self) -> i64 {
        self.p1.area(&self.p2)
    }
}

// fn point_inside(boundary: &[Point], p: &Point) -> bool {
//     let cos: f64 = boundary
//         .windows(2)
//         .map(|pair| {
//             let p1 = &pair[0];
//             let p2 = &pair[1];

//             let x1 = (p.x - p1.x) as f64;
//             let y1 = (p.y - p1.y) as f64;

//             let v1_norm = (x1.powi(2) + y1.powi(2)).sqrt();

//             if v1_norm.is_nan() {
//                 return 0.0;
//             }

//             let x2 = (p2.x - p1.x) as f64;
//             let y2 = (p2.y - p1.y) as f64;

//             let v2_norm = (x2.powi(2) + y1.powi(2)).sqrt();

//             if v2_norm.is_nan() {
//                 return 0.0;
//             }

//             let cos = (x1 * x2 + y1 * y2) / (v1_norm * v2_norm);

// //             println!("{p1:?} {p2:?} {cos}");
//             cos
//         })
//         .fold(0.0, |acc, v| (acc + v).rem_euclid(1.0));

// //     println!("{p:?} {cos:?}");

//     cos < 1e-3
// }

fn point_ray_crosses_edge_left(e: &Edge, target: &Point) -> bool {
    let res = ((e.p1.y.min(e.p2.y) as f64) < target.y as f64 + 0.1
        && target.y as f64 + 0.1 <= e.p1.y.max(e.p2.y) as f64
        && e.p1.x <= target.x);
    // || ((e.p1.y.min(e.p2.y) as f64) < target.y as f64 - 0.1
    //     && target.y as f64 - 0.1 <= e.p1.y.max(e.p2.y) as f64
    //     && e.p1.x <= target.x);

    if res {
        //         println!("{:?} {:?} {res}", e.p1, e.p2);
    }

    return res;
}

fn point_inside_boundary(boundary: &[Edge], p: &Point) -> bool {
    let n: i64 = boundary
        .iter()
        .map(|e| point_ray_crosses_edge_left(e, p) as i64)
        .sum();

    //     println!("{:?}", n);

    n % 2 == 1
}

fn solve_p2(points: &[Point]) -> Result<i64> {
    let mut boundary: Vec<Edge> = points
        .windows(2)
        .map(|pair| Edge {
            p1: pair[0],
            p2: pair[1],
        })
        .collect();

    boundary.push(Edge {
        p1: points[points.len() - 1],
        p2: points[0],
    });

    let rectange = points
        .iter()
        .enumerate()
        .flat_map(|(i, p1)| {
            points[i + 1..]
                .iter()
                .map(move |p2| Rectange { p1: *p1, p2: *p2 })
        })
        .filter(|r| r.is_inside(&boundary))
        .max_by_key(|r| r.area())
        .ok_or(anyhow!("Not enough points"))?;

    //     println!("{rectange:?} {}", rectange.area());
    Ok(rectange.area())
}

#[test]
fn test_p1() {
    let points = read_flie("data/day_9.txt").unwrap();
    let res = solve_p1(&points).unwrap();

    assert_eq!(res, 50);
}

#[test]
fn test_p1_task() {
    let points = read_flie("data/day_9_task.txt").unwrap();
    let res = solve_p1(&points).unwrap();

    assert_eq!(res, 4776487744);
}

#[test]
fn test_p2() {
    let points = read_flie("data/day_9.txt").unwrap();
    let res = solve_p2(&points).unwrap();

    assert_eq!(res, 24);
}
#[test]
fn test_p2_custom() {
    let points = read_flie("data/day_9_custom.txt").unwrap();
    let res = solve_p2(&points).unwrap();

    assert_eq!(res, 18);
}

// #[test]
// fn test_p1_task() {
//     let points = read_flie("data/day_9_task.txt").unwrap();
//     let res = solve_p1(&points).unwrap();

//     assert_eq!(res, 4776487744);
// }
//
#[test]
fn test_edge_intersect_cross() {
    let e1 = Edge {
        p1: Point { x: 1, y: 1 },
        p2: Point { x: 1, y: 5 },
    };
    let e2 = Edge {
        p1: Point { x: 0, y: 3 },
        p2: Point { x: 2, y: 3 },
    };

    assert!(e1.cross_intersect(&e2));
    assert!(e2.cross_intersect(&e1));
}
#[test]
fn test_edge_overlap_v() {
    let e1 = Edge {
        p1: Point { x: 1, y: 1 },
        p2: Point { x: 1, y: 5 },
    };
    let e2 = Edge {
        p1: Point { x: 1, y: 4 },
        p2: Point { x: 1, y: 8 },
    };

    assert_eq!(e1.overlap_out_point(&e2), Some(Point { x: 1, y: 1 }));
    assert_eq!(e2.overlap_out_point(&e1), Some(Point { x: 1, y: 8 }));
}
#[test]
fn test_edge_overlap_h() {
    let e1 = Edge {
        p1: Point { x: 1, y: 1 },
        p2: Point { x: 5, y: 1 },
    };
    let e2 = Edge {
        p1: Point { x: 4, y: 1 },
        p2: Point { x: 8, y: 1 },
    };

    assert_eq!(e1.overlap_out_point(&e2), Some(Point { x: 1, y: 1 }));
    assert_eq!(e2.overlap_out_point(&e1), Some(Point { x: 8, y: 1 }));
}

// #[test]
// fn test_edge_intersect_h() {
//     let e1 = Edge {
//         p1: Point { x: 1, y: 1 },
//         p2: Point { x: 5, y: 1 },
//     };
//     let e2 = Edge {
//         p1: Point { x: 4, y: 1 },
//         p2: Point { x: 8, y: 1 },
//     };

//     assert!(e1.intersect(&e2));
//     assert!(e2.intersect(&e1));
// }

fn main() {
    let points = read_flie("data/day_9_task.txt").unwrap();

    let mut boundary: Vec<Edge> = points
        .windows(2)
        .map(|pair| Edge {
            p1: pair[0],
            p2: pair[1],
        })
        .collect();

    boundary.push(Edge {
        p1: points[points.len() - 1],
        p2: points[0],
    });

    // let rect = Rectange {
    //     p1: Point { x: 9, y: 3 },
    //     p2: Point { x: 4, y: 6 },
    // };

    //     // println!("{}", e1.intersect(&e2));

    //     // println!("{:?}", rect.edges());
    //     // println!("{}", rect.is_inside(&boundary));

    // let e1 = Edge {
    //     p1: Point { x: 4, y: 6 },
    //     p2: Point { x: 9, y: 6 },
    // };
    // let e2 = Edge {
    //     p1: Point { x: 4, y: 6 },
    //     p2: Point { x: 7, y: 6 },
    // };

    //     // println!("{:?}", e1.overlap_out_point(&e2));
    //     // println!(
    //     "{:?}",
    //     point_inside_boundary(&boundary, &Point { x: 9, y: 6 })
    // );

    //     // println!("{}", e1.cross_intersect(&e2));
    //     // println!("{}", e2.cross_intersect(&e1));

    // let mut boundary: Vec<Point> = points.to_vec();
    // boundary.push(points[0]);

    let res = solve_p2(&points).unwrap();
    //
    // let n = point_valid(&boundary, &Point { x: 7, y: 4 });
    //     // println!("{n}");

    println!("{res:?}");
}
