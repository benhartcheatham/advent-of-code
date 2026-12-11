use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::fs;
use std::io;

use aocutils::coord::Coord;
use aocutils::grid::algo::djikstra;
use aocutils::grid::direction::DIRECTIONS;
use aocutils::grid::in_bounds;
use aocutils::timeln;
use iter_tools::Itertools;

fn traverse(grid: &[Vec<char>], _: Coord, cost: usize, next: Coord) -> usize {
    let ch = grid[next.x as usize][next.y as usize];
    if ch == '#' { usize::MAX } else { cost + 1 }
}

fn solve_grid1(grid: &[Vec<char>], robots: Vec<Coord>, mut shelters: Vec<Coord>) -> usize {
    let mut sum = 0;

    for r in robots {
        let mut used = 0;
        for (i, s) in shelters.iter().enumerate() {
            if let Some(path) = djikstra(grid, r, *s, traverse) {
                sum += path.len() - 1;
                used = i;
                break;
            }
        }

        shelters.remove(used);
    }

    sum
}

#[derive(PartialEq, Eq, Debug)]
struct RobotState {
    coords: Vec<Coord>,
    cost: usize,
}

impl RobotState {
    fn new(coords: Vec<Coord>, cost: usize) -> Self {
        Self { coords, cost }
    }
}

impl PartialOrd for RobotState {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for RobotState {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.cost.cmp(&other.cost)
    }
}

fn move_robots(grid: &[Vec<char>], curr: &[Coord], dir: Coord) -> Vec<Coord> {
    curr.iter()
        .map(|c| {
            let n = *c + dir;
            if in_bounds(grid, n) && grid[n.x as usize][n.y as usize] != '#' {
                n
            } else {
                *c
            }
        })
        .collect()
}

fn heuristic(
    robots: &[Coord],
    shelters: &[Coord],
    shortest: &HashMap<(Coord, Coord), usize>,
) -> usize {
    *robots
        .iter()
        .zip(shelters)
        .map(|(r, s)| shortest.get(&(*r, *s)).unwrap())
        .max()
        .unwrap()
}

fn solve_grid2(grid: &[Vec<char>], robots: Vec<Coord>, mut shelters: Vec<Coord>) -> usize {
    let mut shortest = HashMap::new();
    let mut goals = Vec::new();

    for i in 0..grid.len() {
        for j in (0..grid[i].len()).filter(|j| grid[i][*j] != '#') {
            let c = Coord::new(i as i64, j as i64);

            for s in &shelters {
                if c == *s {
                    shortest.insert((*s, *s), 0);
                } else if let Some(path) = djikstra(grid, c, *s, traverse) {
                    shortest.insert((c, *s), path.len());
                }
            }
        }
    }

    // Djikstra to get the pairs of shelters to robots
    for (i, r) in robots.iter().enumerate() {
        let mut used = 0;

        for (j, s) in shelters.iter().enumerate() {
            if let Some(path) = djikstra(grid, *r, *s, traverse) {
                goals.push((i, *path.last().unwrap()));
                used = j;
                break;
            }
        }

        shelters.remove(used);
    }

    let goals: Vec<Coord> = goals
        .into_iter()
        .sorted_by(|(i, _), (j, _)| i.cmp(j))
        .map(|(_, c)| c)
        .collect();

    // A* to find the shortest path

    // First usize is cost, second is cost + heuristic
    let mut costs: HashMap<Vec<Coord>, (usize, usize)> = HashMap::new();
    let mut open: BinaryHeap<Reverse<RobotState>> = BinaryHeap::new();

    let h = heuristic(&robots, &goals, &shortest);
    costs.insert(robots.clone(), (0, h));

    open.push(std::cmp::Reverse(RobotState::new(robots, h)));
    while let Some(rs) = open.pop() {
        let v = rs.0.coords;
        if v.iter().zip(&goals).all(|(r, g)| r == g) {
            return costs.get(&v).unwrap().0;
        }

        for d in DIRECTIONS.iter().map(|d| Into::<Coord>::into(*d)) {
            let neighbor: Vec<Coord> = move_robots(grid, &v, d);
            if v == neighbor {
                continue;
            }

            let cost = costs.get(&v).unwrap().0 + 1;
            let ncost = costs
                .entry(neighbor.clone())
                .or_insert((usize::MAX, usize::MAX))
                .0;

            if cost < ncost {
                let hcost = cost + heuristic(&neighbor, &goals, &shortest);
                costs.insert(neighbor.clone(), (cost, hcost));
                let nrs = std::cmp::Reverse(RobotState::new(neighbor, hcost));
                open.push(nrs);
            }
        }
    }

    0
}

fn solve<F>(input: &str, solve_fn: F) -> usize
where
    F: Fn(&[Vec<char>], Vec<Coord>, Vec<Coord>) -> usize,
{
    let mut res = 1;

    let mut grid = Vec::new();
    let mut robots = Vec::new();
    let mut shelters = Vec::new();
    let mut i = 0;
    for line in input.lines() {
        if line.trim().is_empty() {
            // run the simulation beep boop
            res *= solve_fn(&grid, robots, shelters);

            grid = Vec::new();
            robots = Vec::new();
            shelters = Vec::new();
            i = 0;
            continue;
        }

        let mut row = Vec::new();
        for (j, ch) in line.char_indices() {
            row.push(ch);

            if ch == '@' {
                robots.push(Coord::new(i as i64, j as i64));
            } else if ch == 'S' {
                shelters.push(Coord::new(i as i64, j as i64));
            }
        }

        i += 1;
        grid.push(row);
    }

    res * solve_fn(&grid, robots, shelters)
}

fn part1(input: &str) -> usize {
    solve(input, solve_grid1)
}

fn part2(input: &str) -> usize {
    solve(input, solve_grid2)
}

pub fn run(benchmark: bool) -> io::Result<()> {
    let input = fs::read_to_string("inputs/2026/day10.txt");

    if let Err(e) = input {
        if e.kind() == io::ErrorKind::NotFound {
            println!("Input file not found!");
        }

        Err(e)
    } else {
        if benchmark {
            timeln!("part1: {}", part1(input.as_ref().unwrap()));
            timeln!("part2: {}", part2(input.as_ref().unwrap()));
        } else {
            println!("part1: {}", part1(input.as_ref().unwrap()));
            println!("part2: {}", part2(input.as_ref().unwrap()));
        }

        Ok(())
    }
}
