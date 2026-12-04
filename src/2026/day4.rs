use std::fs;
use std::io;

use aocutils::timeln;

fn pattern_valid(barcode: &str, len: usize) -> bool {
    for i in 0..len {
        let mut curr = barcode.chars().nth(i).unwrap();

        for ch in barcode.chars().skip(i).step_by(len) {
            if ch != curr {
                if curr == '?' {
                    curr = ch;
                } else if ch != '?' {
                    return false;
                }
            }
        }
    }

    true
}

fn find_pattern(barcode: &str) -> i32 {
    (1..barcode.len())
        .find(|i| pattern_valid(barcode, *i))
        .unwrap_or(barcode.len()) as i32
}

fn part1(input: &str) -> i32 {
    input.lines().map(find_pattern).sum()
}

fn part2(input: &str) -> i32 {
    let barcode = input.lines().fold(String::new(), |mut acc, e| {
        acc.push_str(e);
        acc
    });

    find_pattern(&barcode)
}

pub fn run(benchmark: bool) -> io::Result<()> {
    let input = fs::read_to_string("inputs/2026/day4.txt");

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
