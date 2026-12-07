use std::collections::HashMap;
use std::fs;
use std::io;

use aocutils::timeln;
use regex::Regex;
use z3::SatResult;
use z3::Solver;
use z3::ast::Int;
use z3::ast::Real;

fn make_vars(p: &str, map: &mut HashMap<String, (Real, Real)>) {
    if !map.contains_key(p) {
        map.insert(p.to_string(), (Real::fresh_const(&format!("{}_x", p)), Real::fresh_const(&format!("{}_y", p))));
    }
}

fn solve(input: &str, vars: &mut HashMap<String, (Real, Real)>) -> z3::Model {
    let at = Regex::new(r"(\w+) is at (\d+),(\d+)").unwrap();
    let from = Regex::new(r"(\w+) is ([+-]+\d+),([+-]+\d+) from (\w+)").unwrap();
    let between = Regex::new(r"(\w+) is between (\w+) and (\w+)").unwrap();

    let solver = Solver::new();
    for line in input.lines() {
        if let Some(c) = at.captures(line) {
            make_vars(&c[1], vars);
            let (x, y) = (c[2].parse::<i64>().unwrap(), c[3].parse::<i64>().unwrap());

            let (cx, cy) = vars.get(&c[1]).unwrap();
            solver.assert(cx.eq(Real::from_int(&Int::from_i64(x))));
            solver.assert(cy.eq(Real::from_int(&Int::from_i64(y))));
        } else if let Some(c) = from.captures(line) {
            make_vars(&c[1], vars);
            make_vars(&c[4], vars);

            let (ax, ay) = vars.get(&c[1]).unwrap();
            let (bx, by) = vars.get(&c[4]).unwrap();
            let x = Real::from_int(&Int::from_i64(c[2].strip_prefix("+")
                        .unwrap_or(&c[2])
                        .parse::<i64>()
                        .unwrap()));
            let y = Real::from_int(&Int::from_i64(c[3].strip_prefix("+")
                        .unwrap_or(&c[3])
                        .parse::<i64>()
                        .unwrap()));

            solver.assert(ax.eq(bx + x));
            solver.assert(ay.eq(by + y));
        } else if let Some(c) = between.captures(line) {
            make_vars(&c[1], vars);
            make_vars(&c[2], vars);
            make_vars(&c[3], vars);

            let (ax, ay) = vars.get(&c[1]).unwrap();
            let (bx, by) = vars.get(&c[2]).unwrap();
            let (cx, cy) = vars.get(&c[3]).unwrap();

            solver.assert(ax.eq((bx + cx) / Real::from_int(&Int::from_i64(2))));
            solver.assert(ay.eq((by + cy) / Real::from_int(&Int::from_i64(2))));
        } else {
            panic!("Invalid input: {}", line);
        }
    }


    assert_eq!(solver.check(), SatResult::Sat);
    solver.get_model().unwrap()
}

fn part1(input: &str) -> String {
    let mut vars = HashMap::new();
    let model = solve(input, &mut vars);

    let (shovelx, shovely) = vars.get("SHOVEL").unwrap();
    let p1x = model.eval(shovelx, true).unwrap();
    let p1y = model.eval(shovely, true).unwrap();
    let (xx, xy) = vars.get("X").unwrap();
    let p2x = model.eval(xx, true).unwrap();
    let p2y = model.eval(xy, true).unwrap();
    format!("({},{})\npart2: ({},{})", p1x, p1y, p2x, p2y)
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
        } else {
            println!("part1: {}", part1(input.as_ref().unwrap()));
        }

        Ok(())
    }
}
