use std::fs;
use std::io;

use aocutils::timeln;

fn parse_input(input: &str, part2: bool) -> (String, usize, usize) {
    let mut lines = input
        .lines()
        .map(|l| l.split(":").collect::<Vec<&str>>()[1].trim());
    let password = lines.next().unwrap().to_string();
    let mut start = lines.next().unwrap().parse::<usize>().unwrap();
    let length = lines.next().unwrap().parse::<usize>().unwrap();

    if part2 {
        start += 100_000_000_000_000;
    }

    (password, start, length)
}

fn part1(input: &str) -> String {
    let (mut password, start, length) = parse_input(input, false);

    let mut n = 1;
    while password.len() < start + length {
        let slice = password.chars().skip(n - 1).take(n).collect::<String>();
        password += &slice.chars().rev().collect::<String>();
        n += 1;
    }

    password.chars().skip(start - 1).take(length).collect()
}

// Returns (n, len), where @n is the number of iterations required to hit (start + length),
// and @len is the length of the nth step of the algorithm plus init.len().
fn get_required_n(init: &str, start: usize, length: usize) -> (usize, usize) {
    let mut n = 1;
    let mut len = init.len();

    while len < (start + length) {
        len += n;
        n += 1;
    }

    (n, len)
}

fn part2(input: &str) -> String {
    let (password, start, length) = parse_input(input, false);
    let (reqn, flen) = get_required_n(&password, start, length);

    let mut v = Vec::from_iter(password.as_bytes());
    let mut n = 1;
    while (v.len() - password.len()) < 2 * reqn - 1 {
        for i in (0..n).rev() {
            v.push(v[n + i - 1]);
        }

        n += 1;
    }

    println!("{}", v.iter().skip(reqn + 2).copied().map(|b| char::from(*b)).collect::<String>());
    let idx = flen - start;
    println!("idx: {}", idx);
    v.into_iter()
        .skip(reqn + 2)
        .rev()
        .skip(idx)
        .take(length)
        .map(|b| char::from(*b))
        .collect::<String>()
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
