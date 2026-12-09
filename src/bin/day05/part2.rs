use crate::buttons::{Button, reachable};

/// Adds up every number a four-digit screen can show after any number of presses,
/// counting each number once.
///
/// "Any number of presses" just means the search keeps going until a press finds nothing new.
/// It always stops, because the screen only has 10,000 possible numbers (0 to 9999).
pub fn solve(buttons: &[Button]) -> u64 {
    reachable(buttons, usize::MAX, Button::press_on_four_digit_screen)
        .iter()
        .sum()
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
