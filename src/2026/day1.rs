use std::cmp::Ordering;
use std::collections::HashMap;
use std::fs;
use std::io;

use aocutils::timeln;

fn find<F>(input: &str, func: F) -> i32
where
    F: Fn(i32, i32) -> Ordering,
{
    let mut ids = HashMap::new();

    for id in input.lines().map(|l| l.parse::<i32>().unwrap()) {
        ids.entry(id).and_modify(|e| *e += 1).or_insert(1);
    }

    let mut sorted: Vec<(i32, i32)> = ids.keys().map(|k| (*k, *ids.get(&k).unwrap())).collect();
    sorted.sort_by(|(_, a), (_, b)| func(*a, *b));

    sorted
        .into_iter()
        .map(|(id, _)| id)
        .take(3)
        .reduce(|acc, e| acc * e)
        .unwrap()
}

fn part1(input: &str) -> i32 {
    find(input, |x, y| x.cmp(&y).reverse())
}

fn part2(input: &str) -> i32 {
    find(input, |x, y| x.cmp(&y))
}

pub fn run(benchmark: bool) -> io::Result<()> {
    let input = fs::read_to_string("inputs/2026/day01.txt");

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
