mod part1;
mod part2;
mod wiring;

use std::fs;

fn main() {
    let input =
        fs::read_to_string("inputs/day06.txt").expect("save your puzzle input to inputs/day06.txt");
    let wiring = wiring::read_wiring(&input); // read once, both parts reuse it
    println!("Part 1: {}", part1::solve(&wiring));
    println!("Part 2: {}", part2::solve(&wiring));
}
