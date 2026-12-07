mod day_1;
mod day_2;

fn main(){
    println!("Day 1 part 1: {}", day_1::part_1::solve(1));
    println!("Day 1 part 2: {}", day_1::part_1::solve(-1));

    println!("Day 2 part 1: {}", day_2::part_1::solve());
    println!("Day 2 part 2: {}", day_2::part_2::solve());
}