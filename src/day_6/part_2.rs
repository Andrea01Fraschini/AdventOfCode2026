use std::{collections::HashMap, fs::read_to_string};

use crate::day_6::part_1::{Graph, parse_and_insert};


// 6 . . . . . . . . .
// 5 . . . . . . . . .
// 4 . . . . . . . . .
// 3 . . . . . . . . .
// 2 2 . 7 . . . . . .
// 1 . . . . . . . . .
// 0 . 1 3 . . . . . .
//   0 1 2 3 4 5 6 7 8


pub fn solve() -> usize {
    let file = read_to_string("src/day_6/input.txt").expect("Failed to read input file");
    let content = file.trim();

    let file = read_to_string("src/day_6/input.txt").expect("Failed to read input file");
    let content = file.trim();
    
    let mut graph = Graph::new();

    for line in content.lines(){
        parse_and_insert(&mut graph, line).expect("There was a problem parsing the graph");
    }

    let mut coordinates = HashMap::<usize, (usize, usize)>::new();
    coordinates.insert(1, (47, 30));
    coordinates.insert(2, (29, 59));
    coordinates.insert(3, (56, 35));


    

    graph.len()
}