use std::{collections::{HashMap, hash_map::Entry}, fs::read_to_string};
use itertools::Itertools;

pub enum Instr{
    Append{value: usize},
    Multiply{value: usize},
    Divide{value: usize},
    Substitute{a: usize, b: usize},
    Octal,
    Backspace,
}

enum BracketedExpr{
    SingleArg(String),
    DoubleArgs(usize, usize),
}

impl Instr{
    fn parse_bracketed_expr(s: &str) -> Option<BracketedExpr>{
        let content = s.strip_prefix('[')?
            .strip_suffix(']')?;

        if let Some((Ok(a), Ok(b))) = content.split("->").map(|c| c.parse::<usize>()).next_tuple(){
            return Some(BracketedExpr::DoubleArgs(a, b));
        }

        Some(BracketedExpr::SingleArg(content.to_owned()))
    }

    fn parse_single_arg_expression(s: &str) -> Option<Instr>{
        match s {
            "oct" => Some(Instr::Octal),
            "bksp" => Some(Instr::Backspace),
            _ => {
                if let Some(stripped) = s.strip_prefix('*'){
                    let value: usize = stripped.parse().ok()?;
                    return Some(Instr::Multiply { value })
                }

                if let Some(stripped) =  s.strip_prefix('/'){
                    let value: usize = stripped.parse().ok()?;
                    return Some(Instr::Divide { value })
                }
                
                let value: usize = s.parse().ok()?;
                Some(Instr::Append { value })
            }
        }
    }

    pub fn parse(s: &str) -> Self{
        if let Some(expr) = Instr::parse_bracketed_expr(s){
            return match expr{
                BracketedExpr::DoubleArgs(a, b) => Instr::Substitute { a, b },
                BracketedExpr::SingleArg(s) => Instr::parse_single_arg_expression(s.as_str())
                    .expect("No weird stuff should be here at this point"),
            }
        }
        
        panic!("Fatal error: it was not possible to parse string: {}", s);
    }

    pub fn apply(&self, current_value: &usize) -> usize{
        match self{
            Instr::Append { value } => current_value*10+value,
            Instr::Multiply { value } => current_value*value,
            Instr::Divide { value } => current_value/value,
            Instr::Substitute { a, b } => {
                current_value.to_string()
                    .replace(a.to_string().as_str(), b.to_string().as_str())
                    .parse()
                    .expect("should only replace numbers with numbers")
            },
            Instr::Octal => format!("{:o}", current_value).parse().expect("should only parse numbers"),
            Instr::Backspace => current_value / 10,
        }
    }
}

const MAX_INSTR: usize = 3;

pub fn solve(is_part_2: bool) -> usize {
    let file = read_to_string("src/day_5/input.txt").expect("Failed to read input file");
    let content = file.trim();

    let available_instructions: Vec<Instr> = content.split(' ').map(Instr::parse).collect();

    let mut steps_per_value = HashMap::<usize, usize>::new();

    steps_per_value.insert(0, 0);

    let mut frontier = vec![0usize];

    // If we're in part 2 then there's no limit to the instrcutions length
    let loop_limit = if is_part_2 {None} else {Some(MAX_INSTR)};

    for step in 1..{
        if loop_limit.is_some_and(|x| step > x){
            break;
        }

        let mut next_frontier = Vec::new();

        for value in &frontier{
            for instr in &available_instructions{
                let next_value = instr.apply(value);
                
                // If next value is more than 4 digits 
                // and we're in part 2, skip it
                if next_value > 9999 && is_part_2{
                    continue;
                }

                // if entry is empty, then it's the first time we reach this value
                // and since we're doing BFS, it's for sure the shortest path, so we insert.
                if let Entry::Vacant(entry) = steps_per_value.entry(next_value){
                    entry.insert(step);
                    next_frontier.push(next_value);
                }
            }
        }

        if next_frontier.is_empty(){
            break;
        }

        frontier = next_frontier;

    }

    steps_per_value.keys().sum()
}