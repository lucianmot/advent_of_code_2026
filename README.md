# Advent of Code 2026

Solutions to [Advent of Code 2026](https://adventofcode.com/2026) in Rust, written while learning the language.

## Progress

| Day | Puzzle | Part 1 | Part 2 | Approach |
|---|---|:-:|:-:|---|
| 1 | [Dusty Shed](https://adventofcode.com/2026/day/1) | ⭐ | ⭐ | Count each ID in a fixed-size array where the ID is the index, then keep a 3-place leaderboard in a single pass. Part 2 reuses the same code with the comparison flipped (least common instead of most common). |
| 2 | [Fulminating Farmland](https://adventofcode.com/2026/day/2) | ⭐ | ⭐ | Part 1: the total distance is the robot's final position on the endless track, which is 6 for every lap it starts plus the colour it ends on. A step starts a new lap whenever the next colour isn't further along `roygbv`. Part 2: the greedy rearrangement uses up each colour at 6 per letter, then steps backwards (r → v → b → g → y → o) to the nearest colour left, losing 1 per colour stepped back. So the answer is 6 × the number of letters, minus how far back along that order the last colour present is. |
| 3 | [Foggy Forest](https://adventofcode.com/2026/day/3) | ⭐ | ⭐ | Part 1: every square's top edge is two trees in the same row, and the bottom corners are then fixed (same columns, `size` rows down), so each pair of trees in a row needs two lookups. Part 2: any two trees can be one side of a square, seen as an arrow. Turning that arrow 90° gives the other two corners. Each square is counted once by only using the side whose arrow points right, and only pairs whose other corners can still land on the map are tried. |
| 4 | [Perilous Pier](https://adventofcode.com/2026/day/4) | ⭐ | | Find the shortest repeating pattern that matches every known colour, with `?` matching anything. Two positions come from the same slot of the pattern exactly when they're a multiple of its length apart, so a length works when none of its multiples is a *clashing shift*: a distance at which two different known colours line up. Each shift is checked once and remembered, comparing the barcode with itself in blocks of 64 so the compiler can use SIMD. Part 2 glues all the lines into one 20,000-colour barcode. |
| 5 | [Rhythmic Factory](https://adventofcode.com/2026/day/5) | ⭐ | | A breadth-first search from 0: each press only expands the numbers that are new, and a `HashSet` remembers every number seen. The buttons are an `enum`, and the search takes "what a press does" as a function. Part 2 caps the screen at 9999 (a press that would go past it does nothing) and searches until a press finds nothing new. |
| 6 | [Obscured Airfield](https://adventofcode.com/2026/day/6) | ⭐ | | Lay the grid out with no searching: the top row runs from a corner (2 wires) along the edge (fewer than 4 wires) to the next corner, and in every later row the light below each light is its only neighbour not yet placed. Part 1 is then the middle of the middle row. Part 2 tries the 8 ways to turn and flip the grid until lights 1, 2 and 3 land on their given coordinates. |

## Running

Puzzle inputs aren't included in this repo, because [Advent of Code](https://adventofcode.com/2026/about) asks people not to share them. Save yours as `inputs/dayNN.txt`, for example `inputs/day01.txt`, then:

```sh
cargo run --release --bin day01   # print the answers
cargo test --bin day01            # check the code against the puzzle's examples
```

You need stable Rust with the 2024 edition, which you can install with [rustup](https://rustup.rs).

## Layout

Each day is its own program under `src/bin/`, laid out the same way:

```
src/bin/day01/
├── main.rs    reads the input, parses it once, and prints both answers
├── ids.rs     shared by both parts: parsing and checking the input, plus any common logic
├── part1.rs   pub fn solve(parsed input) -> answer
└── part2.rs   pub fn solve(parsed input) -> answer
```

The shared file is named after what the input is: `ids.rs` (day 1), `colours.rs` (day 2), `forest.rs` (day 3), `barcodes.rs` (day 4). Each part's `solve` takes the parsed input rather than raw text.

Tests sit next to the code they check, in `#[cfg(test)]` modules, and start from the examples in the puzzle text.

## Tooling

- **rustfmt** (`cargo fmt`) handles formatting.
- **clippy** (`cargo clippy`) runs with the stricter `pedantic` lints, set up in `Cargo.toml`.
- **`unsafe` code is forbidden.**
- **Overflow checks stay on in release builds**, so an integer overflow crashes the program instead of quietly giving a wrong answer.
