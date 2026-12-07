use std::{collections::HashMap, fs::read_to_string};

pub const WAYPOINTS: &str = "roygbv";

pub fn get_step_map(waypoints: &str) -> HashMap<char, usize>{
    let num_waypoints = waypoints.len();
    let mut step_map = HashMap::<char, usize>::with_capacity(num_waypoints);
    for (idx, waypoint) in waypoints.chars().enumerate(){
        step_map.insert(waypoint, idx);
    }

    step_map
}

pub fn get_program_distance(program: &str, map: Option<HashMap<char, usize>>) -> usize{
    let step_map = map.unwrap_or_else(|| get_step_map(WAYPOINTS));

    let num_waypoints = WAYPOINTS.len();
    let mut distance = 0;
    let mut position = 0;

    for step in program.chars(){
        let mut new_position = step_map[&step];

        if position >= new_position{
            new_position += num_waypoints;
        }

        let dist = new_position - position;
        
        distance += dist;
        position = (position + dist) % num_waypoints;
    }

    distance
}

pub fn solve() -> usize {
    let file = read_to_string("src/day_2/input.txt").expect("Failed to read input file");
    let program = file.trim();

    get_program_distance(program, None)
}