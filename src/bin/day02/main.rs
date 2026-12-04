mod colours;
mod part1;
mod part2;

use std::fs;

fn main() {
    let input =
        fs::read_to_string("inputs/day02.txt").expect("save your puzzle input to inputs/day02.txt");
    let program = colours::read_program(&input); // check the input once, both parts reuse it
    println!("Part 1: {}", part1::solve(program));
    println!("Part 2: {}", part2::solve(program));
}
