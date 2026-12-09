use std::fs::read_to_string;

use crate::day_3::part_1::{populate_grid, read_elem};

pub fn is_rotated_square(grid: &Vec<bool>, grid_size: usize, x: usize, y: usize, side_size: usize, rotation: usize) -> bool{
    read_elem(&grid, grid_size, x + side_size, y + rotation)
    && read_elem(&grid, grid_size, x - rotation, y + side_size)
    && read_elem(&grid, grid_size, x + side_size - rotation, y + side_size + rotation)
}

pub fn solve() -> usize {
    let file = read_to_string("src/day_3/input.txt").expect("Failed to read input file");
    let content = file.trim();

    let (grid_size, grid) = populate_grid(content);

    let mut num_squares = 0;

    // for every element in the grid (except the last ones)
    // check if it's the top left corner of a (rotated) square
    for y in 0..grid_size-1{
        for x in 0..grid_size-1{
            let current_elem = read_elem(&grid, grid_size, x, y);

            if current_elem{
                let max_square_size = grid_size-y.max(x);
                
                for size in 1..max_square_size{
                    let max_rotation = x.min(grid_size - (y + size)) + 1;

                    
                    for rotation in 0..max_rotation{
                        if is_rotated_square(&grid, grid_size, x, y, size, rotation){
                            num_squares += 1;
                        }
                    }
                }

            }
        }
    }

    num_squares
}