use std::collections::HashMap;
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
    let mut waypoints = Vec::from(['o', 'y', 'g', 'b', 'v', 'r']);
    let mut counts: HashMap<char, usize> = HashMap::new();
    let mut program = String::new();

    for ch in input.trim_end().chars() {
        counts.entry(ch).and_modify(|e| *e += 1).or_insert(1);
    }

    waypoints = waypoints
        .into_iter()
        .filter(|w| counts.contains_key(w))
        .collect();

    let mut next = waypoints.len() - 1;
    while !waypoints.is_empty() {
        let wp = waypoints.remove(next);

        program += &wp.to_string().repeat(*counts.get(&wp).unwrap());

        if next != 0 {
            next -= 1;
        }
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
