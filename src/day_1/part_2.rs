use std::{collections::{BinaryHeap, HashMap}, fs::read_to_string};

#[derive(PartialEq, Ord, Eq)]
struct Item{
    value: i32,
    count: u32,
}

impl PartialOrd for Item{
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        other.count.partial_cmp(&self.count)
    }
}

pub fn solve() -> i32 {
    let file = read_to_string("src/day_1/input.txt").expect("Failed to read input file");
    let lines = file.lines();

    // for storing counts
    let mut counter = HashMap::<i32, Item>::new();
    // for storing the most frequent
    let mut scoreboard = BinaryHeap::<Item>::new();

    for line in lines{
        let num: i32 = line.parse().unwrap();
        
        if counter.contains_key(&num){
            let count = counter[&num].count + 1;
            counter.insert(num, Item{value: num, count});
        } else {
            counter.insert(num, Item{value: num, count: 0});
        }
    }

    for value in counter.into_values(){
        scoreboard.push((value));
    }
    
    // Take the top 3 most frequent numbers and multiply them together
    let first = scoreboard.pop().unwrap();
    let second = scoreboard.pop().unwrap();
    let third = scoreboard.pop().unwrap();

    println!("The 3 most common IDs are:");
    println!("1°)\t{} with a count of {}", first.value, first.count);
    println!("2°)\t{} with a count of {}", second.value, second.count);
    println!("3°)\t{} with a count of {}", third.value, third.count);

    first.value * second.value * third.value
}