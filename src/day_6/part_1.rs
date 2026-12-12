use std::{collections::{HashMap, HashSet}, error::Error, fs::read_to_string};


type Graph = HashMap<usize, HashSet<usize>>;

fn parse_and_insert(graph: &mut Graph, s: &str) -> Result<(), Box<dyn Error>> {

    let (head, tail) = s.split_once('-').ok_or("missing separator '-'")?;
    let node: usize = head.trim().parse()?;

    let connected_nodes = tail
        .split(',')
        .map(|n| n.trim().parse::<usize>())
        .collect::<Result<Vec<_>, _>>()?;

    for connected_node in connected_nodes {
        graph.entry(node).or_default().insert(connected_node);
        graph.entry(connected_node).or_default().insert(node);
    }

    Ok(())
}

pub fn solve() -> usize {
    let file = read_to_string("src/day_6/input.txt").expect("Failed to read input file");
    let content = file.trim();
    
    let mut graph = Graph::new();

    for line in content.lines(){
        parse_and_insert(&mut graph, line).expect("There was a problem parsing the graph");
    }

    graph.len()
}