use std::fs;
use std::io;
use std::ops::Deref;

use aocutils::timeln;

#[derive(Debug)]
enum Op {
    Add(i64),
    Sub(i64, bool),
    Greater(Box<Op>, i64),
    Less(Box<Op>, i64),
}

impl Op {
    fn apply(&self, acc: i64) -> i64 {
        use Op::*;

        match self {
            Add(x) => acc + x,
            Sub(x, first) => {
                if *first {
                    x - acc
                } else {
                    acc - x
                }
            }
            Greater(op, c) => {
                if acc > *c {
                    match op.deref() {
                        Add(x) => acc + x,
                        Sub(x, first) => {
                            if *first {
                                x - acc
                            } else {
                                acc - x
                            }
                        }
                        _ => panic!("Invalid operation: {:?}", op),
                    }
                } else {
                    acc
                }
            }
            Less(op, c) => {
                if acc < *c {
                    match op.deref() {
                        Add(x) => acc + x,
                        Sub(x, first) => {
                            if *first {
                                x - acc
                            } else {
                                acc - x
                            }
                        }
                        _ => panic!("Invalid operation: {:?}", op),
                    }
                } else {
                    acc
                }
            }
        }
    }
}

impl From<&str> for Op {
    fn from(value: &str) -> Self {
        let parts: Vec<&str> = value.split_whitespace().skip(2).collect();

        let op = if parts[1] == "+" {
            Op::Add(
                parts[0]
                    .parse::<i64>()
                    .unwrap_or(parts[2].parse::<i64>().unwrap()),
            )
        } else {
            if let Ok(i) = parts[0].parse::<i64>() {
                Op::Sub(i, true)
            } else {
                Op::Sub(parts[2].parse::<i64>().unwrap(), false)
            }
        };

        match parts.len() {
            3 => op,
            7 => {
                if parts[5] == ">" {
                    Op::Greater(Box::new(op), parts[6].parse::<i64>().unwrap())
                } else {
                    Op::Less(Box::new(op), parts[6].parse::<i64>().unwrap())
                }
            }
            _ => panic!("Invalid conversion: {}", value),
        }
    }
}

fn part1(input: &str) -> i64 {
    let mut acc = 2026;

    for line in input.lines() {
        let op: Op = line.into();
        acc = op.apply(acc);
    }

    acc
}

fn part2(_input: &str) -> usize {
    0
}

pub fn run(benchmark: bool) -> io::Result<()> {
    let input = fs::read_to_string("inputs/2026/day11_example.txt");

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
