use std::fs;
use std::io;

use aocutils::coord::Coord;
use aocutils::grid::direction::*;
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

fn reduce(grid: &mut [Vec<Vec<GridDirection>>], x: usize, y: usize, part2: bool) -> bool {
    let dirs = grid[x][y].clone();

    let mut fixed_neighbors = Vec::new();
    for d in &dirs {
        let c = Coord::new(x as i64, y as i64) + Into::<Coord>::into(*d);

        if !in_bounds(grid, c) || !grid[c.x as usize][c.y as usize].contains(&d.invert()) {
            grid[x][y].retain(|d2| d != d2);
            continue;
        }

        if grid[c.x as usize][c.y as usize].len() == 2 {
            fixed_neighbors.push((*d, c));
        }
    }

    if fixed_neighbors.len() == 2 {
        let (d1, n1) = fixed_neighbors[0];
        let (d2, n2) = fixed_neighbors[1];

        if grid[n1.x as usize][n1.y as usize].contains(&d1.invert())
            && grid[n2.x as usize][n2.y as usize].contains(&d2.invert())
        {
            grid[x][y] = vec![d1, d2];
        }
    } else if part2 && fixed_neighbors.len() == 1 && grid[x][y].len() > 2 {
        let (mut d, mut c) = fixed_neighbors[0];
        let mut next = grid[c.x as usize][c.y as usize].clone();

        while next.len() == 2 {
            next.retain(|d2| *d2 != d.invert());
            d = next[0];
            c += d.into();
            next = grid[c.x as usize][c.y as usize].clone();
        }

        if next.len() > 2 {
            let start = Coord::new(x as i64, y as i64);

            if start.manhattan(&c) == 1 {
                for d in grid[x][y].clone() {
                    if start + Into::<Coord>::into(d) == c {
                        grid[x][y].retain(|d2| d != *d2);
                        grid[c.x as usize][c.y as usize].retain(|d2| d.invert() != *d2);
                        break;
                    }
                }
            }
        }
    }

    grid[x][y].len() != dirs.len()
}

fn reduce_grid(grid: &mut [Vec<Vec<GridDirection>>], part2: bool) {
    loop {
        let mut reduced = false;

        for i in 0..grid.len() {
            for j in 0..grid[i].len() {
                if grid[i][j].len() != 2 && reduce(grid, i, j, part2) {
                    reduced = true;
                }
            }
        }

        if !reduced {
            break;
        }
    }
}

fn create_grid(input: &str) -> Vec<Vec<Vec<GridDirection>>> {
    input
        .lines()
        .map(|row| {
            row.chars()
                .map(trace_to_dirs)
                .collect::<Vec<Vec<GridDirection>>>()
        })
        .collect()
}

fn grid_cost(grid: &[Vec<Vec<GridDirection>>]) -> usize {
    grid.iter()
        .enumerate()
        .map(|(i, row)| {
            row.iter()
                .enumerate()
                .map(|(j, dirs)| dirs_to_cost(dirs) * (1000 * j + i + 1))
                .sum::<usize>()
        })
        .sum()
}

fn part1(input: &str) -> usize {
    let mut grid = create_grid(input);

    reduce_grid(&mut grid, false);

    grid_cost(&grid)
}

fn part2(input: &str) -> usize {
    let mut grid = create_grid(input);

    reduce_grid(&mut grid, false);
    reduce_grid(&mut grid, true);

    grid_cost(&grid)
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
