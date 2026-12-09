mod barcodes;
mod part1;
mod part2;

use std::fs;

fn main() {
    let input =
        fs::read_to_string("inputs/day04.txt").expect("save your puzzle input to inputs/day04.txt");
    let barcodes = barcodes::read_barcodes(&input); // read and check once, both parts reuse it
    println!("Part 1: {}", part1::solve(&barcodes));
    println!("Part 2: {}", part2::solve(&barcodes));
}
