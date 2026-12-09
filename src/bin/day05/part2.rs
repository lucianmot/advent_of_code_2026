use crate::buttons::{Button, LARGEST_ON_SCREEN};

/// Adds up every number a four-digit screen can show after any number of presses,
/// counting each number once.
///
/// The same breadth-first search as part 1, with two differences:
/// - "Any number of presses" means: keep pressing until a press finds nothing new. That always
///   happens, because the screen only has 10,000 possible numbers.
/// - The screen only shows 0 to 9999, so instead of a `HashSet`, `seen` is a plain array with one
///   true/false per possible number. The number itself is the position, so checking and marking a
///   number needs no hashing at all (the same idea as day 1's counts).
pub fn solve(buttons: &[Button]) -> u64 {
    let position =
        |number: u64| usize::try_from(number).expect("a four-digit number fits in usize");

    let mut seen = [false; 10_000]; // seen[n]: has the screen shown n yet?
    let mut newest = vec![0];
    seen[0] = true;
    let mut total = 0;

    while !newest.is_empty() {
        let mut next = Vec::new();
        for &value in &newest {
            for &button in buttons {
                let result = button.press_on_four_digit_screen(value);
                debug_assert!(result <= LARGEST_ON_SCREEN);
                if !seen[position(result)] {
                    seen[position(result)] = true;
                    total += result;
                    next.push(result);
                }
            }
        }
        newest = next;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::buttons::read_buttons;

    #[test]
    fn example_total() {
        let buttons = read_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]");
        assert_eq!(solve(&buttons), 35_332_647);
    }
}
