use anyhow::{Error as AnyhowError, Result, anyhow};

use std::collections::hash_map::{Entry, HashMap};
use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
use std::fmt::Debug;
use std::fs::File;
use std::hash::Hash;
use std::io::{BufRead, BufReader};

struct DiGraph<T>
where
    T: PartialEq + Eq,
{
    nodes: Vec<T>,
    adj_dict: HashMap<usize, HashSet<usize>>,
}

impl<T> Debug for DiGraph<T>
where
    T: PartialEq + Eq + Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (k, v) in self.adj_dict.iter() {
            let vals: Vec<_> = v.iter().map(|e| self.node(*e).unwrap()).collect();

            writeln!(f, "{:?}: {vals:?}", self.node(*k).unwrap())?;
        }

        Ok(())
    }
}

impl<T> DiGraph<T>
where
    T: PartialEq + Eq,
{
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            nodes: Vec::with_capacity(capacity),
            adj_dict: HashMap::with_capacity(capacity),
        }
    }

    pub fn add_node(&mut self, node: T) -> Result<usize, usize> {
        if let Some(idx) = self.nodes.iter().position(|v| *v == node) {
            return Err(idx);
        }

        self.nodes.push(node);
        self.adj_dict.insert(self.nodes.len() - 1, HashSet::new());
        Ok(self.nodes.len() - 1)
    }

    pub fn add_edge(&mut self, a: usize, b: usize) -> Result<()> {
        if a >= self.nodes.len() || b >= self.nodes.len() {
            Err(anyhow!("invalid node idx"))
        } else {
            self.adj_dict.get_mut(&a).unwrap().insert(b);
            Ok(())
        }
    }

    pub fn adj(&self, node_idx: usize) -> impl Iterator<Item = usize> {
        self.adj_dict.get(&node_idx).unwrap().iter().copied()
    }

    pub fn node(&self, idx: usize) -> Option<&T> {
        self.nodes.get(idx)
    }
    pub fn idx(&self, node: &T) -> Option<usize> {
        self.nodes
            .iter()
            .enumerate()
            .find_map(|(i, n)| if *n == *node { Some(i) } else { None })
    }
    pub fn n_nodes(&self) -> usize {
        self.nodes.len()
    }

    fn topo_order(&self, start: usize) -> Vec<usize> {
        let mut visited = vec![false; self.n_nodes()];
        let mut order = Vec::new();

        fn visit<T: Eq>(
            u: usize,
            graph: &DiGraph<T>,
            visited: &mut [bool],
            order: &mut Vec<usize>,
        ) {
            if visited[u] {
                return;
            }
            visited[u] = true;
            for v in graph.adj(u) {
                visit(v, graph, visited, order);
            }
            order.push(u);
        }

        visit(start, self, &mut visited, &mut order);
        order.reverse();
        order
    }
}

fn load_file(path: &str) -> Result<DiGraph<String>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let lines: Vec<_> = reader
        .lines()
        .map(|l| l.map_err(|_| anyhow!("io error")))
        .collect::<Result<_>>()?;

    let mut graph = DiGraph::with_capacity(lines.len());

    for line in lines.iter() {
        let (a, adj_a) = line
            .split_once(":")
            .ok_or(anyhow!("Failed to parse line `{line}`"))?;

        let i = graph.add_node(a.trim().to_string()).unwrap_or_else(|i| i);

        for b in adj_a.split_whitespace() {
            let j = graph.add_node(b.to_string()).unwrap_or_else(|i| i);

            graph.add_edge(i, j)?;
        }
    }

    Ok(graph)
}

#[derive(Clone, Debug)]
struct Path {
    none: u128,
    fft: u128,
    dac: u128,
    both: u128,
}

impl Path {
    fn empty() -> Self {
        Self {
            none: 0,
            fft: 0,
            dac: 0,
            both: 0,
        }
    }
}

fn solve_p2(graph: &DiGraph<String>) -> Result<u128> {
    let mut n_pathes: HashMap<usize, Path> = HashMap::with_capacity(graph.n_nodes());
    // let mut queue: VecDeque<usize> = VecDeque::new();

    let start = graph
        .idx(&"svr".to_string())
        .ok_or(anyhow!("no start find"))?;
    let stop = graph
        .idx(&"out".to_string())
        .ok_or(anyhow!("no stop find"))?;
    let dac = graph
        .idx(&"dac".to_string())
        .ok_or(anyhow!("no dac find"))?;
    let fft = graph
        .idx(&"fft".to_string())
        .ok_or(anyhow!("no fft find"))?;

    // queue.push_back(start);
    n_pathes.insert(
        start,
        Path {
            none: 1,
            fft: 0,
            dac: 0,
            both: 0,
        },
    );

    for current in graph.topo_order(start) {
        let current_step = n_pathes
            .get(&current)
            .ok_or(anyhow!("something wrong"))?
            .clone();

        for adj in graph.adj(current) {
            let next_step = n_pathes.entry(adj).or_insert_with(Path::empty);

            if adj == dac {
                next_step.both += current_step.both + current_step.fft;
                next_step.dac += current_step.dac + current_step.none;
            } else if adj == fft {
                next_step.both += current_step.both + current_step.dac;
                next_step.fft += current_step.fft + current_step.none;
            } else {
                next_step.none += current_step.none;
                next_step.dac += current_step.dac;
                next_step.fft += current_step.fft;
                next_step.both += current_step.both;
            };
        }
    }

    Ok(match n_pathes.get(&stop) {
        None => 0,
        Some(path) => {
            println!("{path:?}");
            path.both
        }
    })
}

// #[test]
// fn test_p1() {
//     let graph = load_file("data/day_11.txt").unwrap();

//     let res = solve_p1(&graph).unwrap();

//     assert_eq!(res, 5);
// }
// #[test]
// fn test_p1_task() {
//     let graph = load_file("data/day_11_task.txt").unwrap();
//     let res = solve_p1(&graph).unwrap();

//     assert_eq!(res, 574);
// }
#[test]
fn test_p2() {
    let graph = load_file("data/day_11_p2.txt").unwrap();

    let res = solve_p2(&graph).unwrap();

    assert_eq!(res, 2);
}
#[test]
fn test_p2_task() {
    let graph = load_file("data/day_11_task.txt").unwrap();
    let res = solve_p2(&graph).unwrap();

    assert_eq!(res, 306594217920240);
}

fn main() {
    let graph = load_file("data/day_11_task.txt").unwrap();

    let res = solve_p2(&graph).unwrap();
    println!("{res}");
}
