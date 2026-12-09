mod buttons;
mod part1;
mod part2;

use std::fs;

fn main() {
    let input =
        fs::read_to_string("inputs/day05.txt").expect("save your puzzle input to inputs/day05.txt");
    let buttons = buttons::read_buttons(&input); // read once, both parts reuse them
    println!("Part 1: {}", part1::solve(&buttons));
    println!("Part 2: {}", part2::solve(&buttons));
}
