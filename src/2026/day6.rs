use std::collections::HashSet;
use std::fs;
use std::io;

use aocutils::coord::Coord;
use aocutils::graph::*;
use aocutils::timeln;

const PART2_LABEL: &str = "2026";
const PART2_COORDS: [Coord; 3] = [
    Coord { x: 47, y: 30 },
    Coord { x: 29, y: 59 },
    Coord { x: 56, y: 35 },
];

fn part1(input: &str) -> i32 {
    let mut graph: Graph<i32> = Graph::new();

    for mut parts in input.lines().map(|l| l.split("-")) {
        let nid: &str = parts.next().unwrap();
        let edges: Vec<&str> = parts.next().unwrap().split(",").collect();

        let v = if let Some(v) = graph.find_vertex_by_label(nid) {
            v.get_id()
        } else {
            graph.add_vertex(0, Some(nid))
        };

        for e in edges {
            if let Some(v2) = graph.find_vertex_by_label(e) {
                graph.add_edge_bidirectional(v, v2.get_id(), 1);
            } else {
                let v2 = graph.add_vertex(0, Some(e));
                graph.add_edge_bidirectional(v, v2, 1);
            }
        }
    }

    while graph.len() > 1 {
        let to_remove: Vec<GraphID> = graph
            .iter()
            .filter(|v| v.iter().count() < 4)
            .map(|v| v.get_id())
            .collect();

        for id in to_remove {
            graph.remove_vertex(id);
        }
    }

    graph.iter().next().unwrap().label.parse::<i32>().unwrap()
}

fn part2(input: &str) -> String {
    let mut graph: Graph<i32> = Graph::new();
    let mut distances = [0, 0, 0];

    for mut parts in input.lines().map(|l| l.split("-")) {
        let nid: &str = parts.next().unwrap();
        let edges: Vec<&str> = parts.next().unwrap().split(",").collect();

        let v = if let Some(v) = graph.find_vertex_by_label(nid) {
            v.get_id()
        } else {
            graph.add_vertex(0, Some(nid))
        };

        for e in edges {
            if let Some(v2) = graph.find_vertex_by_label(e) {
                graph.add_edge_bidirectional(v, v2.get_id(), 1);
            } else {
                let v2 = graph.add_vertex(0, Some(e));
                graph.add_edge_bidirectional(v, v2, 1);
            }
        }
    }

    let known: Vec<GraphID> = ["1", "2", "3"]
        .iter()
        .map(|l| graph.find_vertex_by_label(l).unwrap().get_id())
        .collect();
    let needle = graph.find_vertex_by_label(PART2_LABEL).unwrap().get_id();

    for i in 0..known.len() {
        let dists = graph.djikstra(known[i]);
        distances[i] = dists.iter().find(|(id, _)| *id == needle).unwrap().1;
    }

    // This came from Claude. It's doing trilateration with manhattan distances
    // to find the possible location(s) of the fourth point.

    // This is the set of possible x and y coordinates for one of the squares
    // on the rotated grid
    let mut cand = HashSet::new();
    for dx in -distances[0]..(distances[0] + 1) {
        let dy = distances[0] - dx.abs();
        cand.insert((PART2_COORDS[0].x + dx, PART2_COORDS[0].y + dy));
        cand.insert((PART2_COORDS[0].x + dx, PART2_COORDS[0].y - dy));
    }

    // This finds the intersections of the squares
    // Correct one is (41, 37)
    format!(
        "[{}]",
        cand.into_iter()
            .filter(|(x, y)| {
                PART2_COORDS
                    .iter()
                    .zip(distances)
                    .skip(1)
                    .all(|(c, d)| (x - c.x).abs() + (y - c.y).abs() == d)
            })
            .map(|(x, y)| Coord::new(x, y).to_string())
            .collect::<Vec<String>>()
            .join(", ")
    )
}

pub fn run(benchmark: bool) -> io::Result<()> {
    let input = fs::read_to_string("inputs/2026/day6.txt");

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
            println!("part2: {:?}", part2(input.as_ref().unwrap()));
        }

        Ok(())
    }
}
