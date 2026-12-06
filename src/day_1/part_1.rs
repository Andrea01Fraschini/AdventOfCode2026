use std::{collections::HashMap, fs::read_to_string};

pub fn solve(order: i32) -> i32 {
    let file = read_to_string("src/day_1/input.txt").expect("Failed to read input file");
    let lines = file.lines();

    // for storing counts
    let mut counter = HashMap::<i32, i32>::new();
    // for storing the top 3 most frequent
    let mut podium = Vec::<(i32, i32)>::with_capacity(4);

    for line in lines{
        let num: i32 = line.parse().unwrap();
        // entry allows to manipulate value in the hasmap in-place
        *counter.entry(num).or_insert(0) += 1;
    }

    let sign = order.signum();

    for (&num, &count) in &counter{
        podium.push((num, count));

        // if there are more than 3 values, remove the smallest
        if podium.len() > 3{

            // enumerate to get the index with the values,
            // min_by_key on the count
            // double .1 to first get the value and then the count
            // unwrap because there's alwasy a minimum with len > 3
            let min_index = podium.iter()
                .enumerate()
                .min_by_key(|x| x.1.1 * sign)
                .unwrap().0;

            podium.swap_remove(min_index);
        }
    }
    
    podium.iter().fold(1, |acc, x| acc*x.0)
}