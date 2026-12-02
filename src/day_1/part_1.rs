use std::fs::read_to_string;

pub fn solve() -> i32 {
    let mut input_numbers = Vec::<i32>::new();

    for line in read_to_string("src/day_1/input.txt").expect("Failed to read input file").lines().into_iter(){
        input_numbers.push(line.parse().unwrap())
    } 
    println!("Found {} input numbers", input_numbers.len());
    
    // Take the top 3 most frequent numbers and multiply them together
    0
}