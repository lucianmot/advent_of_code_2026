use std::fs;

const TOP: usize = 3; // how many of the most common IDs to multiply
const MAX_ID: usize = 1000; // every ID in the input is below this

fn part1(input: &str) -> u64 {
    // counts[id] = how many times that ID appears. The ID itself is the position in the array.
    let mut counts = [0u32; MAX_ID];

    // Build each number digit by digit, instead of splitting lines and calling parse().
    let mut id = 0;
    let mut in_number = false;
    for &byte in input.as_bytes() {
        match byte {
            b'0'..=b'9' => {
                id = id * 10 + (byte - b'0') as usize;
                in_number = true;
            }
            b'\n' => {
                if in_number {
                    counts[id] += 1;
                }
                id = 0;
                in_number = false;
            }
            b'\r' | b' ' | b'\t' => {}
            _ => panic!("unexpected character {:?} in input", byte as char),
        }
    }
    if in_number {
        counts[id] += 1; // the last line had no newline after it
    }

    let top = top_ids(&counts);
    assert!(
        top[TOP - 1].0 > 0,
        "need at least {TOP} distinct IDs (is the input file empty?)"
    );
    if top[TOP - 1].0 == top[TOP].0 {
        eprintln!("warning: tie for place {TOP} at count {}", top[TOP].0);
    }

    top[..TOP].iter().map(|&(_, id)| id as u64).product()
}

/// One pass over the counts, keeping the TOP + 1 most common IDs as (count, id), highest first.
/// The extra slot is only there to spot a tie for last place. Equal counts go to the smaller ID.
fn top_ids(counts: &[u32; MAX_ID]) -> [(u32, usize); TOP + 1] {
    let mut top = [(0, 0); TOP + 1];
    for (id, &count) in counts.iter().enumerate() {
        if count > top[TOP].0 {
            // Shift smaller entries down one slot, then drop this one into its place.
            let mut i = TOP;
            while i > 0 && count > top[i - 1].0 {
                top[i] = top[i - 1];
                i -= 1;
            }
            top[i] = (count, id);
        }
    }
    top
}

fn main() {
    let input = fs::read_to_string("inputs/day01.txt")
        .expect("save your puzzle input to inputs/day01.txt");
    println!("Part 1: {}", part1(&input));
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn handles_windows_line_endings_and_no_trailing_newline() {
        assert_eq!(part1("57\r\n57\r\n43\r\n76"), 57 * 43 * 76);
    }
}
