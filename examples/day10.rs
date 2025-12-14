use anyhow::{Error as AnyhowError, Result, anyhow};
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::fs::File;
use std::hash::Hash;
use std::io::{BufRead, BufReader};

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct State {
    state: Vec<u32>,
}

use good_lp::variable::ProblemVariables;
use good_lp::{
    Constraint, Expression, Solution, SolverModel, Variable, constraint, microlp, variable,
    variables,
};

impl State {
    fn empty() -> Self {
        Self { state: vec![] }
    }

    fn from_brakets(brakets: &str) -> Self {
        let state: Vec<u32> = brakets[1..brakets.len() - 1]
            .chars()
            .enumerate()
            .filter_map(|(i, c)| if c == '#' { Some(i as u32) } else { None })
            .collect();

        Self { state }
    }

    fn from_parentheses(parentheses: &str) -> Result<Self> {
        let state: Vec<u32> = parentheses[1..parentheses.len() - 1]
            .split(',')
            .map(|v| Ok(v.parse::<u32>()?))
            .collect::<Result<_>>()?;

        Ok(Self { state })
    }

    fn xor(&self, other: &State) -> State {
        let mut state = vec![];

        for n in self.state.iter() {
            if other.state.binary_search(n).is_err()
                && let Err(i) = state.binary_search(n)
            {
                state.insert(i, *n);
            }
        }
        for n in other.state.iter() {
            if self.state.binary_search(n).is_err()
                && let Err(i) = state.binary_search(n)
            {
                state.insert(i, *n);
            }
        }

        State { state }
    }
}

#[derive(Debug)]
struct Task {
    target: State,
    transitions: Vec<State>,
    weights: Vec<u16>,
}

fn read_flie(path: &str) -> Result<Vec<Task>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    reader
        .lines()
        .map(|l| -> Result<Task> {
            let line = l?;
            let blocks: Vec<_> = line.split_whitespace().collect();

            let target = State::from_brakets(blocks[0]);

            let weights: Vec<u16> = blocks[blocks.len() - 1]
                .trim_matches(['{', '}'])
                .split(',')
                .map(|c| {
                    c.parse::<u16>()
                        .or(Err(anyhow!("failed to parse char {c}")))
                })
                .collect::<Result<_>>()?;

            let transitions: Vec<State> = blocks[1..blocks.len() - 1]
                .iter()
                .map(|&b| State::from_parentheses(b))
                .collect::<Result<_>>()?;

            Ok(Task {
                target,
                transitions,
                weights,
            })
        })
        .collect()
}

fn solve_p1_task(task: &Task) -> Result<usize> {
    let mut queue: VecDeque<(State, usize)> = VecDeque::new();
    let mut visited: HashSet<State> = HashSet::new();

    queue.push_back((State::empty(), 0));

    while let Some((current, dist)) = queue.pop_front() {
        if visited.contains(&current) {
            continue;
        }

        if current == task.target {
            return Ok(dist);
        }

        for transition in task.transitions.iter() {
            queue.push_back((current.xor(transition), dist + 1));
        }

        visited.insert(current);
    }

    Err(anyhow!("Failed to reach the end"))
}

#[test]
fn test_xor() {
    let s1 = State { state: vec![1, 2] };
    let s2 = State { state: vec![2, 3] };

    assert_eq!(s1.xor(&s2), State { state: vec![1, 3] });
    assert_eq!(s2.xor(&s1), State { state: vec![1, 3] });
}

#[test]
fn test_p1() {
    let tasks = read_flie("data/day_10.txt").unwrap();

    let res: usize = tasks.iter().map(solve_p1_task).sum::<Result<_>>().unwrap();

    assert_eq!(res, 7);
}
#[test]
fn test_p1_task() {
    let tasks = read_flie("data/day_10_task.txt").unwrap();

    let res: usize = tasks.iter().map(solve_p1_task).sum::<Result<_>>().unwrap();

    assert_eq!(res, 520);
}

const W_SIZE: usize = 10;

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct JolState {
    weights: [u16; W_SIZE],
}

impl JolState {
    fn empty() -> Self {
        Self {
            weights: [0; W_SIZE],
        }
    }

    fn add(&self, other: &State, target_weights: &[u16]) -> Option<JolState> {
        let mut weights = self.weights;

        for v in other.state.iter() {
            let i = *v as usize;

            let n = weights[i] + 1;
            if n > target_weights[i] {
                return None;
            }
            weights[i] = n;
        }

        Some(JolState { weights })
    }
    fn sub(&self, other: &State, target_weights: &[u16]) -> Option<JolState> {
        let mut weights = self.weights;

        for v in other.state.iter() {
            let i = *v as usize;

            if let Some(n) = weights[i].checked_sub(1)
                && n <= target_weights[i]
            {
                weights[i] = n;
            } else {
                return None;
            }
        }

        Some(JolState { weights })
    }

    fn fits_forward(&self, target_weights: &[u16]) -> bool {
        self.weights
            .iter()
            .zip(target_weights)
            .all(|(&a, &b)| a <= b / 2 + 1)
    }
    fn fits_backward(&self, target_weights: &[u16]) -> bool {
        self.weights
            .iter()
            .zip(target_weights)
            .all(|(&a, &b)| a >= (b / 2).saturating_sub(1))
    }
}

fn iter_p2_forward(task: &Task, max_size: u16) -> HashMap<JolState, usize> {
    let mut queue: VecDeque<(JolState, usize)> = VecDeque::new();

    let start = JolState::empty();

    let mut visited: HashMap<JolState, usize> = HashMap::new();

    queue.push_back((start, 0));

    while let Some((current, steps)) = queue.pop_front() {
        if !current.fits_forward(&task.weights) {
            continue;
        }
        if visited.contains_key(&current) {
            continue;
        }

        for transition in task.transitions.iter() {
            if let Some(next_state) = current.add(transition, &task.weights) {
                queue.push_back((next_state, steps + 1));
            }
        }

        visited.insert(current, steps);
    }

    visited
}
fn iter_p2_backward(task: &Task, max_size: u16) -> HashMap<JolState, usize> {
    let total_size = task.weights.iter().sum::<u16>();

    let mut queue: VecDeque<(JolState, usize)> = VecDeque::new();

    let mut weights: [u16; W_SIZE] = [0; W_SIZE];

    for (i, v) in task.weights.iter().enumerate() {
        weights[i] = *v;
    }

    let start = JolState { weights };

    let mut visited: HashMap<JolState, usize> = HashMap::new();

    queue.push_back((start, 0));

    while let Some((current, steps)) = queue.pop_front() {
        if !current.fits_backward(&task.weights) {
            continue;
        }
        if visited.contains_key(&current) {
            continue;
        }

        for transition in task.transitions.iter() {
            if let Some(next_state) = current.sub(transition, &task.weights) {
                queue.push_back((next_state, steps + 1));
            }
        }

        visited.insert(current, steps);
    }

    visited
}

fn solve_p2_task(task: &Task) -> Result<usize> {
    let mut p = variables!();

    let vars: Vec<_> = task
        .transitions
        .iter()
        .map(|_| p.add(variable().integer().min(0)))
        .collect();

    let mut constraints = vec![];

    for (i, y) in task.weights.iter().enumerate() {
        let mut e: Expression = 0.into();

        for (j, transition) in task.transitions.iter().enumerate() {
            if transition.state.binary_search(&(i as u32)).is_ok() {
                e += vars[j];
            }
        }

        constraints.push(e.eq(*y));
    }

    let mut objective: Expression = 0.into();

    for v in vars.iter() {
        objective += v;
    }

    let solution = p
        .minimise(objective)
        .using(microlp)
        .with_all(constraints)
        .solve()?;

    let res: f64 = vars.iter().map(|v| solution.value(*v)).sum();

    println!("{res:?}");

    Ok(res.round() as usize)

    // vars.add(var_def)

    // let solution =
}

#[test]
fn test_p2() {
    let tasks = read_flie("data/day_10.txt").unwrap();

    let res: usize = tasks.iter().map(solve_p2_task).sum::<Result<_>>().unwrap();

    assert_eq!(res, 33);
}
// #[test]
// fn test_p2_task() {
//     let tasks = read_flie("data/day_10_task.txt").unwrap();

//     let res: usize = tasks.iter().map(solve_p2_task).sum::<Result<_>>().unwrap();

//     assert_eq!(res, 520);
// }

fn main() {
    let tasks = read_flie("data/day_10_task.txt").unwrap();

    let res: Result<usize> = tasks.iter().map(solve_p2_task).sum();

    print!("{res:?}");
}
