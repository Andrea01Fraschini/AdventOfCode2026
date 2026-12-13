use std::{collections::HashSet, fs::read_to_string};

use crate::day_6::part_1::{Graph, parse_and_insert};


fn bfs_distance(graph: &Graph, start: usize, end: usize) -> usize {
    let mut frontier = vec![start];
    let mut visited = HashSet::from([start]);
    let mut step = 0;

    while !frontier.is_empty() {
        let mut next = Vec::new();
        for &node in &frontier {
            if node == end {
                return step;
            }
            for &n in graph.get(&node).into_iter().flatten() {
                if visited.insert(n) {
                    next.push(n);
                }
            }
        }
        frontier = next;
        step += 1;
    }
    panic!("not found!")
}

const END_ID: usize = 2026;

pub fn solve() -> String{
    let file = read_to_string("src/day_6/input.txt").expect("Failed to read input file");
    let content = file.trim();
    
    let mut graph = Graph::new();

    for line in content.lines(){
        parse_and_insert(&mut graph, line).expect("There was a problem parsing the graph");
    }

    let distance_to_1 = bfs_distance(&graph, 1, END_ID);
    let distance_to_2 = bfs_distance(&graph, 2, END_ID);
    let distance_to_3 = bfs_distance(&graph,3, END_ID);

    // Theoretically, 3 manhattan distances are not enough to determine the point
    // in all cases, but if it works then we're done.
    // |x - 47| + |y - 30| = distance_to_1
    // |x - 29| + |y - 59| = distance_to_2
    // |x - 56| + |y - 35| = distance_to_3

    let points: [(usize, usize); 3] = [(47, 30), (29, 59), (56, 35)];
    let distances = [distance_to_1, distance_to_2, distance_to_3];


    // brute force solution :P
    let mut sol = Vec::new();
    for x in 0..=60 {
        for y in 0..=60 {
            let ok = points.iter().zip(distances).all(|(&(cx, cy), d)| {
                (x - cx as i32).abs() + (y - cy as i32).abs() == d as i32
            });
            if ok {
                sol.push((x, y));
            }
        }
    }

    format!("{} soluzioni: {:?}", sol.len(), sol)
}