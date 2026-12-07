use std::fs::read_to_string;

use crate::day_2::part_1::{WAYPOINTS, get_program_distance, get_step_map};

pub fn solve() -> usize {
    let file = read_to_string("src/day_2/input.txt").expect("Failed to read input file");
    let program = file.trim();

    let num_waypoints = WAYPOINTS.len();
    let step_map = get_step_map(WAYPOINTS);

    let mut reordered_program = program.chars().collect::<Vec<char>>();
    
    reordered_program.sort_by(|a, b | {
        let mut a_value = step_map[a];
        let mut b_value = step_map[b];
        
        if a_value == 0{
            a_value = num_waypoints;
        }
        if b_value == 0{
            b_value = num_waypoints;
        }

        a_value.cmp(&b_value).reverse()
    });

    let str_program = &String::from_iter(reordered_program);

    let distance = get_program_distance(str_program, Some(step_map));
    
    distance
}