use std::fs::read_to_string;

pub fn populate_grid(content: &str) -> (usize, Vec<bool>){
    // take the first line length as size
    let grid_size = content.lines().next().unwrap().len();

    let mut grid = Vec::<bool>::with_capacity(grid_size*grid_size);
    for line in content.lines(){
        for char in line.chars(){
            grid.push(char == '#');
        }
    }

    (grid_size, grid)
}

pub fn read_elem(grid: &Vec<bool>, grid_size: usize, x: usize, y: usize) -> bool {
    let index = y*grid_size + x;
    grid.get(index).copied().unwrap_or(false)
}

pub fn is_square(grid: &Vec<bool>, grid_size: usize, x: usize, y: usize, side_size: usize) -> bool{
    read_elem(&grid, grid_size, x+side_size, y)
    && read_elem(&grid, grid_size, x, y+side_size)
    && read_elem(&grid, grid_size, x+side_size, y+side_size)
}

pub fn solve() -> usize {
    let file = read_to_string("src/day_3/input.txt").expect("Failed to read input file");
    let content = file.trim();

    let (grid_size, grid) = populate_grid(content);

    let mut num_squares = 0;

    // for every element in the grid (except the last ones)
    // check if it's the top left corner of a square
    for y in 0..grid_size-1{
        for x in 0..grid_size-1{
            let current_elem = read_elem(&grid, grid_size, x, y);

            if current_elem{
                let max_square_size = grid_size-y.max(x);

                for size in 1..max_square_size{
                    if is_square(&grid, grid_size, x, y, size){
                        num_squares += 1;
                    }
                }

            }
        }
    }

    num_squares
}