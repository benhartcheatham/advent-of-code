use std::fs;
use std::io;

use aocutils::coord::Coord;
use aocutils::grid::direction::GridDirection;
use aocutils::grid::in_bounds;
use aocutils::timeln;

fn dirs_to_cost(dirs: &[GridDirection]) -> usize {
    use GridDirection::*;

    if dirs.len() != 2 {
        return 0;
    }

    match (dirs[0], dirs[1]) {
        (Up, Down) | (Down, Up) => 2,
        (Left, Right) | (Right, Left) => 3,
        (Down, Right) | (Right, Down) => 5,
        (Down, Left) | (Left, Down) => 7,
        (Up, Right) | (Right, Up) => 11,
        (Up, Left) | (Left, Up) => 13,
        _ => panic!(),
    }
}

fn trace_to_dirs(trace: char) -> Vec<GridDirection> {
    use GridDirection::*;

    match trace {
        '.' => vec![Up, Down, Left, Right],
        '|' => vec![Up, Down],
        '-' => vec![Left, Right],
        'F' => vec![Right, Down],
        '7' => vec![Left, Down],
        'L' => vec![Up, Right],
        'J' => vec![Up, Left],
        '#' => vec![],
        _ => panic!(),
    }
}

#[allow(unused)]
fn dirs_to_char(dirs: &[GridDirection]) -> char {
    use GridDirection::*;

    if dirs.is_empty() {
        '#'
    } else if dirs.len() > 2 {
        '.'
    } else {
        match (dirs[0], dirs[1]) {
            (Up, Down) | (Down, Up) => '|',
            (Left, Right) | (Right, Left) => '-',
            (Down, Right) | (Right, Down) => 'F',
            (Down, Left) | (Left, Down) => '7',
            (Up, Right) | (Right, Up) => 'L',
            (Up, Left) | (Left, Up) => 'J',
            _ => panic!(),
        }
    }
}

#[allow(unused)]
fn print_grid(grid: &Vec<Vec<Vec<GridDirection>>>) {
    for row in grid {
        for dirs in row {
            print!("{}", dirs_to_char(dirs));
        }

        println!();
    }

    println!();
}

fn reduce(grid: &mut [Vec<Vec<GridDirection>>], x: usize, y: usize) -> bool {
    let dirs = grid[x][y].clone();

    let mut fixed_neighbors = Vec::new();

    for d in &dirs {
        let c = Coord::new(x as i64, y as i64) + Into::<Coord>::into(*d);

        if !in_bounds(grid, c) || grid[c.x as usize][c.y as usize].is_empty() {
            let i = grid[x][y]
                .iter()
                .enumerate()
                .find(|(_, cd)| *cd == d)
                .unwrap()
                .0;
            grid[x][y].remove(i);

            continue;
        }

        let (cx, cy) = (c.x as usize, c.y as usize);

        if !grid[cx][cy].contains(&d.invert()) {
            let i = grid[x][y]
                .iter()
                .enumerate()
                .find(|(_, cd)| *cd == d)
                .unwrap()
                .0;
            grid[x][y].remove(i);
        }

        if grid[cx][cy].len() == 2 {
            fixed_neighbors.push((d, c));
        }
    }

    if fixed_neighbors.len() == 2 {
        let (d1, n1) = fixed_neighbors[0];
        let (d2, n2) = fixed_neighbors[1];

        if grid[n1.x as usize][n1.y as usize].contains(&d1.invert())
            && grid[n2.x as usize][n2.y as usize].contains(&d2.invert())
        {
            grid[x][y] = vec![*d1, *d2];
        }
    }

    grid[x][y].len() != dirs.len()
}

fn part1(input: &str) -> usize {
    let mut grid: Vec<Vec<Vec<GridDirection>>> = Vec::new();
    let mut cost = 0;

    for line in input.lines() {
        let mut row = Vec::new();

        for ch in line.chars() {
            row.push(trace_to_dirs(ch));
        }

        grid.push(row);
    }

    let mut reduced = true;
    while reduced {
        reduced = false;

        for i in 0..grid.len() {
            for j in 0..grid[i].len() {
                if grid[i][j].len() != 2 && reduce(&mut grid, i, j) {
                    reduced = true;
                }
            }
        }
    }

    for (i, row) in grid.iter().enumerate() {
        for (j, dirs) in row.iter().enumerate() {
            cost += dirs_to_cost(dirs) * (1000 * j + i + 1);
        }
    }

    cost
}

fn part2(_input: &str) -> i32 {
    0
}

pub fn run(benchmark: bool) -> io::Result<()> {
    let input = fs::read_to_string("inputs/2026/day9.txt");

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
