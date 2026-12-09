use crate::buttons::{Button, reachable};

/// Adds up every number the display can show after at most 3 presses, counting each number once.
pub fn solve(buttons: &[Button]) -> u64 {
    reachable(buttons, 3, Button::press).iter().sum()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::buttons::read_buttons;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn example_reaches_exactly_the_listed_numbers() {
        let reached = reachable(&read_buttons(EXAMPLE), 3, Button::press);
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
