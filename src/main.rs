mod day_1;
mod day_2;
mod day_3;
mod day_4;
mod day_5;
mod day_6;

fn main(){
    println!("Day 1\n\tpart 1: {}", day_1::part_1::solve(1));
    println!("\tpart 2: {}", day_1::part_1::solve(-1));

    println!("Day 2\n\tpart 1: {}", day_2::part_1::solve());
    println!("\tpart 2: {}", day_2::part_2::solve());

    println!("Day 3\n\tpart 1: {}", day_3::part_1::solve());
    println!("\tpart 2: {}", day_3::part_2::solve());

    println!("Day 4\n\tpart 1: {}", day_4::part_1::solve());
    println!("\tpart 2: {}", day_4::part_2::solve());
    
    println!("Day 5\n\tpart 1: {}", day_5::part_1::solve(false));
    println!("\tpart 2: {}", day_5::part_1::solve(true));

    println!("Day 6\n\tpart 1: {}", day_6::part_1::solve());
    // println!("\tpart 2: {}", day_5::part_1::solve(true));
}