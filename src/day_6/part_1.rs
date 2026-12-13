use std::{collections::{HashMap, HashSet}, error::Error, fs::read_to_string};


pub type Graph = HashMap<usize, HashSet<usize>>;

pub fn parse_and_insert(graph: &mut Graph, s: &str) -> Result<(), Box<dyn Error>> {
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

pub fn remove_node(graph: &mut Graph, node: usize){
    // remove the node
    let Some(neighbours) = graph.remove(&node) else {return};

    // update the references in the neighbours
    for n in neighbours {
        if let Some(set) = graph.get_mut(&n) {
            set.remove(&node);
        }
    }
}

pub fn remove_border_nodes(graph: &mut Graph){
    // select all nodes that have fewer than 4 neighbours (border nodes)
    let border_nodes: Vec<usize> = graph.iter()
        .filter(|(_, v)| v.len() < 4)
        .map(|(k, _)| *k)
        .collect();

    for node in border_nodes {
        remove_node(graph, node);   
    }
}

pub fn solve() -> usize {
    let file = read_to_string("src/day_6/input.txt").expect("Failed to read input file");
    let content = file.trim();
    
    let mut graph = Graph::new();

    for line in content.lines(){
        parse_and_insert(&mut graph, line).expect("There was a problem parsing the graph");
    }

    // Remove border nodes until there's only one node left
    while graph.len() > 1{
        remove_border_nodes(&mut graph);
    }

    graph.keys().next().copied().expect("There's for sure one")
}