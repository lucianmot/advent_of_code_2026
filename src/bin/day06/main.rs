mod part1;
mod part2;
mod wiring;

use std::fs;

use wiring::{Grid, Wiring};

fn main() {
    let input =
        fs::read_to_string("inputs/day06.txt").expect("save your puzzle input to inputs/day06.txt");
    let grid = Grid::lay_out(&Wiring::read(&input)); // lay the grid out once, both parts reuse it
    println!("Part 1: {}", part1::solve(&grid));
    println!("Part 2: {}", part2::solve(&grid));
}
