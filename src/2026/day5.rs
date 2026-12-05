use std::collections::{HashSet, VecDeque};
use std::fs;
use std::io;
use std::num::ParseIntError;
use std::str::FromStr;

use aocutils::timeln;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Buttons {
    Add(usize),
    Mul(usize),
    Div(usize),
    Repl(usize, usize),
    Oct,
    Bksp,
}

fn repl(mut n: usize, a: usize, b: usize) -> usize {
    let mut new = 0;
    let mut p = 0;

    // Need to do this once outside the loop for when the number is 0
    loop {
        let mut d = n % 10;
        if d == a {
            d = b;
        }

        new += (d % 10) * 10_usize.pow(p);
        n /= 10;
        p += 1;

        if n == 0 {
            break;
        }
    }

    new
}

impl Buttons {
    fn press(&self, n: usize) -> usize {
        use Buttons::*;

        let v = match self {
            Add(x) => (n * 10) + x,
            Mul(x) => n * x,
            Div(x) => n / x,
            Repl(a, b) => repl(n, *a, *b),
            Oct => {
                let octal = format!("{:o}", n);

                octal.parse::<usize>().unwrap()
            }
            Bksp => n / 10,
        };

        if v > 9999 { n } else { v }
    }
}

impl FromStr for Buttons {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let p = &s[1..s.len() - 1];

        if let Some(p) = p.strip_prefix("*") {
            let n = p.parse::<usize>()?;

            return Ok(Buttons::Mul(n));
        }

        if let Some(p) = p.strip_prefix("/") {
            let n = p.parse::<usize>()?;

            return Ok(Buttons::Div(n));
        }

        if p.contains("->") {
            let nums: Vec<usize> = p.split("->").map(|n| n.parse::<usize>().unwrap()).collect();

            return Ok(Buttons::Repl(nums[0], nums[1]));
        }

        if p.eq("oct") {
            return Ok(Buttons::Oct);
        }

        if p.eq("bksp") {
            return Ok(Buttons::Bksp);
        }

        let n = p.parse::<usize>()?;
        Ok(Buttons::Add(n))
    }
}

fn part1(input: &str) -> i32 {
    let buttons: Vec<Buttons> = input
        .split_whitespace()
        .map(|b| b.parse::<Buttons>().unwrap())
        .collect();
    let mut queue = VecDeque::from_iter(buttons.iter().map(|b| (b.press(0), 1)));
    let mut distinct = HashSet::new();

    while let Some((n, npress)) = queue.pop_front() {
        distinct.insert(n);

        if npress == 3 {
            continue;
        }

        for b in &buttons {
            queue.push_back((b.press(n), npress + 1));
        }
    }

    distinct.into_iter().sum::<usize>() as i32
}

fn part2(input: &str) -> i32 {
    let buttons: Vec<Buttons> = input
        .split_whitespace()
        .map(|b| b.parse::<Buttons>().unwrap())
        .collect();
    let mut queue = VecDeque::from_iter(buttons.iter().map(|b| b.press(0)));
    let mut seen = HashSet::new();

    seen.insert(0);

    while let Some(n) = queue.pop_front() {
        if seen.contains(&n) {
            continue;
        }

        seen.insert(n);
        for b in &buttons {
            queue.push_back(b.press(n));
        }
    }

    seen.into_iter().sum::<usize>() as i32
}

pub fn run(benchmark: bool) -> io::Result<()> {
    let input = fs::read_to_string("inputs/2026/day5.txt");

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
