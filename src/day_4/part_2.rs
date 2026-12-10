use std::fs::read_to_string;

use crate::day_4::part_1::compute;


pub fn solve() -> usize {
    let file = read_to_string("src/day_4/input.txt").expect("Failed to read input file");

    let barcode: String = file.trim().lines().flat_map(|e| e.chars()).collect();
    compute(&barcode)
}