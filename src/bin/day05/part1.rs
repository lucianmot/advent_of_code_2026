use std::collections::HashSet;

use crate::buttons::Button;

/// Adds up every number the display can show after at most 3 presses, counting each number once.
pub fn solve(buttons: &[Button]) -> u64 {
    reachable(buttons, 3).iter().sum()
}

/// Every number the display can show after at most `presses` presses, starting from 0.
///
/// Explores one press at a time (breadth-first search). `newest` holds the numbers that were
/// reached for the first time by the previous press, and only those get every button pressed
/// again. A number we've seen before has already been explored, so it's skipped.
///
/// Here the numbers have no upper limit, so `seen` has to be a `HashSet`.
/// Part 2's screen stops at 9999, which lets it use a plain array instead.
fn reachable(buttons: &[Button], presses: usize) -> HashSet<u64> {
    let mut seen = HashSet::from([0]);
    let mut newest = vec![0];
    for _ in 0..presses {
        let mut next = Vec::new();
        for &value in &newest {
            for &button in buttons {
                let result = button.press(value);
                // `insert` returns true only if the number wasn't in the set yet.
                if seen.insert(result) {
                    next.push(result);
                }
            }
        }
        newest = next;
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buttons::read_buttons;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn example_reaches_exactly_the_listed_numbers() {
        let reached = reachable(&read_buttons(EXAMPLE), 3);
        let listed = HashSet::from([
            0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891, 999,
        ]);
        assert_eq!(reached, listed);
    }

    #[test]
    fn example_total() {
        assert_eq!(solve(&read_buttons(EXAMPLE)), 4268);
    }
}
