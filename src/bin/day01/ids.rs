//! Shared by both parts: count how often each ID appears, then rank the IDs by that count.

const MAX_ID: usize = 1000; // every ID in the input is below this
const PICK: usize = 3; // how many IDs to multiply together

/// counts[id] = how many times that ID appears. The ID itself is the position in the array.
pub type Counts = [u32; MAX_ID];

/// Builds each number digit by digit, instead of splitting lines and calling `parse()`.
pub fn count_ids(input: &str) -> Counts {
    let mut counts = [0; MAX_ID];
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
    counts
}

/// Multiplies together the PICK IDs that rank highest, in one pass over the counts.
/// `beats(a, b)` decides whether count `a` ranks above count `b`. IDs that never appear are skipped.
pub fn multiply_ranked(counts: &Counts, beats: impl Fn(u32, u32) -> bool) -> u64 {
    // Leaderboard of (count, id), best first. The extra slot is only there to spot a tie for last place.
    let mut board: [Option<(u32, usize)>; PICK + 1] = [None; PICK + 1];
    for (id, &count) in counts.iter().enumerate() {
        if count == 0 {
            continue; // this ID never appears in the input
        }
        // A count takes a slot if the slot is empty or holds a count it beats.
        // Equal counts never win, so ties go to the smaller ID.
        let wins = |slot: Option<(u32, usize)>| slot.is_none_or(|(c, _)| beats(count, c));
        if wins(board[PICK]) {
            // Shift weaker entries down one slot, then drop this one into its place.
            let mut i = PICK;
            while i > 0 && wins(board[i - 1]) {
                board[i] = board[i - 1];
                i -= 1;
            }
            board[i] = Some((count, id));
        }
    }

    if let (Some((last, _)), Some((next, _))) = (board[PICK - 1], board[PICK])
        && last == next
    {
        eprintln!("warning: tie for place {PICK} at count {last}");
    }

    board[..PICK]
        .iter()
        .map(|slot| slot.expect("need at least 3 distinct IDs (is the input file empty?)"))
        .map(|(_, id)| id as u64)
        .product()
}

#[cfg(test)]
pub const EXAMPLE: &str =
    "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_the_example() {
        let counts = count_ids(EXAMPLE);
        assert_eq!((counts[57], counts[43], counts[55]), (6, 5, 1));
        assert_eq!(counts[0], 0);
    }

    #[test]
    fn handles_windows_line_endings_and_no_trailing_newline() {
        let counts = count_ids("57\r\n57\r\n43\r\n76");
        assert_eq!((counts[57], counts[43], counts[76]), (2, 1, 1));
    }

    #[test]
    fn ties_go_to_the_smaller_id() {
        // Every ID appears once, so both directions pick IDs 1, 2 and 3, and 1 × 2 × 3 = 6
        let counts = count_ids("5\n4\n3\n2\n1\n");
        assert_eq!(multiply_ranked(&counts, |new, old| new > old), 6);
        assert_eq!(multiply_ranked(&counts, |new, old| new < old), 6);
    }
}
