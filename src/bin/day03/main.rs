mod forest;
mod part1;
mod part2;

use std::fs;

fn main() {
    let input =
        fs::read_to_string("inputs/day03.txt").expect("save your puzzle input to inputs/day03.txt");
    let forest = forest::Forest::parse(&input);
    println!("Part 1: {}", part1::solve(&forest));
    println!("Part 2: {}", part2::solve(&forest));
}
