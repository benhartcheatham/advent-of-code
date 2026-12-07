use std::collections::HashMap;
use std::fs;
use std::io;

use aocutils::timeln;
use regex::Regex;

#[derive(Clone, Debug)]
enum Instruction {
    At((f64, f64)),
    From((f64, f64), String),
    Between(String, String),
}

impl Instruction {
    fn resolve(&self, name: &str, map: &mut HashMap<String, Instruction>) -> (f64, f64) {
        use Instruction::*;

        match self {
            At((x, y)) => (*x, *y),
            From((x, y), key) => {
                let base = map.get(key).unwrap().clone();

                let (bx, by) = base.resolve(key, map);
                let coords = (x + bx, y + by);
                map.insert(name.to_string(), At(coords));
                coords
            }
            Between(a, b) => {
                let ca = map.get(a).unwrap().clone().resolve(a, map);
                let cb = map.get(b).unwrap().clone().resolve(b, map);

                let (xmax, xmin) = (ca.0.max(cb.0), ca.0.min(cb.0));
                let (ymax, ymin) = (ca.1.max(cb.1), ca.1.min(cb.1));
                let coords = ((xmax - xmin) / 2.0 + xmin, (ymax - ymin) / 2.0 + ymin);

                map.insert(name.to_string(), At(coords));
                coords
            }
        }
    }
}

fn parse(input: &str) -> (String, Instruction) {
    let at_re = Regex::new(r"(\w+) is at (\d+),(\d+)").unwrap();
    let from_re = Regex::new(r"(\w+) is ([+-]+\d+),([+-]+\d+) from (\w+)").unwrap();
    let between_re = Regex::new(r"(\w+) is between (\w+) and (\w+)").unwrap();

    if let Some(c) = at_re.captures(input) {
        (
            c[1].to_string(),
            Instruction::At((c[2].parse::<f64>().unwrap(), c[3].parse::<f64>().unwrap())),
        )
    } else if let Some(c) = from_re.captures(input) {
        (
            c[1].to_string(),
            Instruction::From(
                (
                    c[2].strip_prefix("+")
                        .unwrap_or(&c[2])
                        .parse::<f64>()
                        .unwrap(),
                    c[3].strip_prefix("+")
                        .unwrap_or(&c[3])
                        .parse::<f64>()
                        .unwrap(),
                ),
                c[4].to_string(),
            ),
        )
    } else if let Some(c) = between_re.captures(input) {
        (
            c[1].to_string(),
            Instruction::Between(c[2].to_string(), c[3].to_string()),
        )
    } else {
        panic!("Invaled input: {}", input);
    }
}

fn part1(input: &str) -> String {
    let mut points = HashMap::new();

    for (name, inst) in input.lines().map(|l| parse(l)) {
        points.insert(name, inst);
    }

    let (x, y) = points
        .get("SHOVEL")
        .unwrap()
        .clone()
        .resolve("SHOVEL", &mut points);
    format!("({}, {})", x, y)
}

fn part2(_input: &str) -> i32 {
    0
}

pub fn run(benchmark: bool) -> io::Result<()> {
    let input = fs::read_to_string("inputs/2026/day7.txt");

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
