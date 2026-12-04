mod ids;
mod part1;
mod part2;

use std::fs;

fn main() {
    let input = fs::read_to_string("inputs/day01.txt")
        .expect("save your puzzle input to inputs/day01.txt");
    let counts = ids::count_ids(&input); // parse once, both parts reuse it
    println!("Part 1: {}", part1::solve(&counts));
    println!("Part 2: {}", part2::solve(&counts));
}
