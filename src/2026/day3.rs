use std::fs;
use std::io;

use aocutils::coord::Coord;
use aocutils::grid::in_bounds;
use aocutils::timeln;

fn check_square(grid: &[Vec<char>], start: Coord) -> i32 {
    let mut count = 0;
    let len = grid[0].len() - start.x as usize;

    for d in (1..len).map(|d| d as i64) {
        let corners = [
            start + Coord::new(0, d),
            start + Coord::new(d, d),
            start + Coord::new(d, 0),
        ];

        if corners
            .iter()
            .all(|c| in_bounds(grid, *c) && grid[c.x as usize][c.y as usize] == '#')
        {
            count += 1;
        }
    }

    count
}

fn part1(input: &str) -> i32 {
    let mut grid = Vec::new();
    let mut count = 0;

    for line in input.lines() {
        grid.push(line.chars().collect::<Vec<char>>());
    }

    let xsize = grid.len();
    let ysize = grid[0].len();

    for i in 0..xsize {
        for j in 0..ysize {
            if grid[i][j] == '#' {
                count += check_square(&grid, Coord::new(i as i64, j as i64));
            }
        }
    }

    count
}

fn check_square2(grid: &[Vec<char>], start: Coord) -> i32 {
    let mut count = 0;
    let mut to_check = Vec::new();

    for i in (start.x + 1)..grid[0].len() as i64 {
        for j in start.y..grid.len() as i64 {
            if grid[i as usize][j as usize] == '#' {
                to_check.push(Coord::new(i, j));
            }
        }
    }

    while let Some(c) = to_check.pop() {
        let dx = c.x - start.x;
        let dy = c.y - start.y;

        let corners = [
            start + Coord::new(-dy, dx),
            c + Coord::new(-dy, dx),
        ];

        if corners
            .iter()
            .all(|c| in_bounds(grid, *c) && grid[c.x as usize][c.y as usize] == '#')
        {
            count += 1;
        }
    }

    count
}

fn part2(input: &str) -> i32 {
    let mut grid = Vec::new();
    let mut count = 0;

    for line in input.lines() {
        grid.push(line.chars().collect::<Vec<char>>());
    }

    let xsize = grid.len();
    let ysize = grid[0].len();

    for i in 0..xsize {
        for j in 0..ysize {
            if grid[i][j] == '#' {
                count += check_square2(&grid, Coord::new(i as i64, j as i64));
            }
        }
    }

    count
}

pub fn run(benchmark: bool) -> io::Result<()> {
    let input = fs::read_to_string("inputs/2026/day3.txt");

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
