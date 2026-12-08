use std::fs;
use std::io;

use aocutils::timeln;

fn parse_input(input: &str) -> (String, usize, usize) {
    let mut lines = input
        .lines()
        .map(|l| l.split(":").collect::<Vec<&str>>()[1].trim());
    let password = lines.next().unwrap().to_string();
    let start = lines.next().unwrap().parse::<usize>().unwrap();
    let length = lines.next().unwrap().parse::<usize>().unwrap();

    (password, start, length)
}

fn get_required_n(password: &str, start: usize, length: usize) -> (usize, usize) {
    let mut len = password.len();
    let mut n = 1;

    while len < (start + length) {
        len += n;
        n += 1;
    }

    (n, len)
}

fn solve(password: &str, start: usize, length: usize) -> String {
    let (required_n, finished_len) = get_required_n(password, start, length);

    let mut v = Vec::from_iter(password.as_bytes());
    let mut n = 1;
    while (v.len() - password.len()) < 2 * required_n - 1 {
        for i in (0..n).rev() {
            v.push(v[n + i - 1]);
        }

        n += 1;
    }

    let idx = finished_len - start - length - 1;
    v.into_iter()
        .skip(required_n + idx)
        .take(length)
        .rev()
        .map(|b| char::from(*b))
        .collect::<String>()
}

fn part1(input: &str) -> String {
    let (password, start, length) = parse_input(input);
    solve(&password, start, length)
}

fn part2(input: &str) -> String {
    let (password, start, length) = parse_input(input);
    solve(&password, start + 100_000_000_000_000, length)
}

pub fn run(benchmark: bool) -> io::Result<()> {
    let input = fs::read_to_string("inputs/2026/day8.txt");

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
