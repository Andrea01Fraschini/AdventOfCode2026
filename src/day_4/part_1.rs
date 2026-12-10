use std::{collections::HashMap, fs::read_to_string};

// r o y g b v

// o??v???y
// 01234012


// ??bg?v??
// 01230123

// TODO: count unique chars
// pub fn get_min_instructions(string: &str) -> usize{
//     string.chars().filter(|c| !c.eq(&'?'))
// }

pub fn is_ok(instr_len: usize, line: &str) -> bool{
    let mut instr = HashMap::<usize, char>::with_capacity(instr_len);
    
    for (i, char) in line.chars().enumerate(){
        let index = i % instr_len;

        if char != '?'{
            let entry = instr.entry(index).or_insert(char);
            if *entry != char {
                return false
            }
        }

    }

    true
}

pub fn compute(line: &str) -> usize{
    for instr_len in 1..=line.len(){
        if is_ok(instr_len, line){
            return instr_len;
        }
    }

    println!("WARNING: no instruction found");
    0
}

pub fn solve() -> usize {
    let file = read_to_string("src/day_4/input.txt").expect("Failed to read input file");
    let content = file.trim();

    let mut cost = 0;
    
    for line in content.lines(){
        cost += compute(line);
    }

    cost
}