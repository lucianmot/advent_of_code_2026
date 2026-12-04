# Advent of Code 2026

Solutions to [Advent of Code 2026](https://adventofcode.com/2026) in Rust, written while learning the language.

## Progress

| Day | Puzzle | Part 1 | Part 2 | Approach |
|---|---|:-:|:-:|---|
| 1 | [Dusty Shed](https://adventofcode.com/2026/day/1) | ⭐ | ⭐ | Count each ID in a fixed-size array where the ID is the index, then keep a 3-place leaderboard in a single pass. Part 2 reuses the same code with the comparison flipped (least common instead of most common). |
| 2 | [Fulminating Farmland](https://adventofcode.com/2026/day/2) | ⭐ | ⭐ | Part 1: the total distance is the robot's final position on the endless track, which is 6 for every lap it starts plus the colour it ends on. A step starts a new lap whenever the next colour isn't further along `roygbv`. Part 2: the greedy rearrangement uses up each colour at 6 per letter, then steps backwards (r → v → b → g → y → o) to the nearest colour left, losing 1 per colour stepped back. So the answer is 6 × the number of letters, minus how far back along that order the last colour present is. |

## Running

Puzzle inputs aren't included in this repo, because [Advent of Code](https://adventofcode.com/2026/about) asks people not to share them. Save yours as `inputs/dayNN.txt`, for example `inputs/day01.txt`, then:

```sh
cargo run --release --bin day01   # print the answers
cargo test --bin day01            # check the code against the puzzle's examples
```

You need stable Rust with the 2024 edition, which you can install with [rustup](https://rustup.rs).

## Layout

Each day is its own program under `src/bin/`:

```
src/bin/day01/
├── main.rs    reads the input and prints both answers
├── part1.rs
├── part2.rs
└── ids.rs     code shared by both parts
```

Tests sit next to the code they check, in `#[cfg(test)]` modules, and start from the examples in the puzzle text.

## Tooling

- **rustfmt** (`cargo fmt`) handles formatting.
- **clippy** (`cargo clippy`) runs with the stricter `pedantic` lints, set up in `Cargo.toml`.
- **`unsafe` code is forbidden.**
- **Overflow checks stay on in release builds**, so an integer overflow crashes the program instead of quietly giving a wrong answer.
