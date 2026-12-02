use std::fs;
use std::io;

use aocutils::timeln;

fn part1(input: &str) -> i32 {
    let waypoints = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut dist = 0;
    let mut pos = 0;

    for ch in input.trim_end().chars() {
        pos = (pos + 1) % waypoints.len();
        dist += 1;

        while ch != waypoints[pos] {
            pos = (pos + 1) % waypoints.len();
            dist += 1;
        }
    }

    dist
}

fn part2(input: &str) -> i32 {
    let waypoints = ['o', 'y', 'g', 'b', 'v', 'r'];
    let mut counts = [0, 0, 0, 0, 0, 0];
    let mut program = String::new();

    for ch in input.trim_end().chars() {
        for i in 0..6 {
            if waypoints[i] == ch {
                counts[i] += 1;
            }
        }
    }

    let mut waypoints: Vec<(char, usize)> = waypoints
        .into_iter()
        .enumerate()
        .filter(|(i, _)| counts[*i] != 0)
        .map(|(i, w)| (w, counts[i]))
        .collect();

    while let Some((wp, cnt)) = waypoints.pop() {
        program += &wp.to_string().repeat(cnt);
    }

    part1(&program)
}

pub fn run(benchmark: bool) -> io::Result<()> {
    let input = fs::read_to_string("inputs/2026/day02.txt");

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
