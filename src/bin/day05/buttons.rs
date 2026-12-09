//! Shared by both parts: the microwave's buttons, reading them, what each one does,
//! and finding every number they can reach.

use std::collections::HashSet;

/// The biggest number part 2's four-digit screen can show.
pub const LARGEST_ON_SCREEN: u64 = 9999;

/// One button on the microwave. Each kind carries just the data it needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    /// `[A]`: puts A on the end of the number. A display of 0 just becomes A.
    Append(u64),
    /// `[*A]`: multiplies by A.
    Multiply(u64),
    /// `[/A]`: divides by A, rounding down.
    Divide(u64),
    /// `[A->B]`: replaces every digit A with the digit B.
    Replace(char, char),
    /// `[oct]`: writes the number in base 8, then reads those digits as an ordinary number.
    Octal,
    /// `[bksp]`: deletes the last digit. A single digit becomes 0.
    Backspace,
}

impl Button {
    /// Reads one button from its label, the text between the brackets, such as `*9` or `0->1`.
    fn parse(label: &str) -> Self {
        let number = |text: &str| -> u64 {
            text.parse()
                .unwrap_or_else(|_| panic!("expected a number in button [{label}]"))
        };
        let digit = |text: &str| -> char {
            match text.chars().collect::<Vec<_>>()[..] {
                [single] if single.is_ascii_digit() => single,
                _ => panic!("expected a single digit in button [{label}]"),
            }
        };

        if label == "oct" {
            Button::Octal
        } else if label == "bksp" {
            Button::Backspace
        } else if let Some(factor) = label.strip_prefix('*') {
            Button::Multiply(number(factor))
        } else if let Some(divisor) = label.strip_prefix('/') {
            Button::Divide(number(divisor))
        } else if let Some((from, to)) = label.split_once("->") {
            Button::Replace(digit(from), digit(to))
        } else {
            Button::Append(number(label))
        }
    }

    /// The number on the display after pressing this button.
    pub fn press(self, value: u64) -> u64 {
        match self {
            // Writing the two numbers side by side and reading them back also covers the
            // "0 just becomes A" rule, because a leading 0 disappears: "07" reads as 7.
            Button::Append(a) => read_number(&format!("{value}{a}")),
            Button::Multiply(a) => value * a,
            Button::Divide(a) => value / a,
            Button::Replace(from, to) => {
                let digits: String = value
                    .to_string()
                    .chars()
                    .map(|digit| if digit == from { to } else { digit })
                    .collect();
                read_number(&digits)
            }
            // `{:o}` formats a number in base 8 (octal).
            Button::Octal => read_number(&format!("{value:o}")),
            // Dividing by 10 and rounding down drops the last digit, and turns a single digit into 0.
            Button::Backspace => value / 10,
        }
    }

    /// Like `press`, but on a screen that shows at most four digits:
    /// a press that would make the number bigger than 9999 does nothing instead.
    pub fn press_on_four_digit_screen(self, value: u64) -> u64 {
        let result = self.press(value);
        if result > LARGEST_ON_SCREEN {
            value
        } else {
            result
        }
    }
}

/// Every number the display can show after at most `presses` presses, starting from 0.
/// `press` says what pressing a button does to a number, so each part can pass in its own rules.
///
/// Explores one press at a time (breadth-first search). `newest` holds the numbers that were
/// reached for the first time by the previous press, and only those get every button pressed
/// again. A number we've seen before has already been explored, so it's skipped. Once a press
/// finds nothing new, pressing more can't either, so the search stops early.
pub fn reachable(
    buttons: &[Button],
    presses: usize,
    press: impl Fn(Button, u64) -> u64,
) -> HashSet<u64> {
    let mut seen = HashSet::from([0]);
    let mut newest = vec![0];
    for _ in 0..presses {
        if newest.is_empty() {
            break;
        }
        let mut next = Vec::new();
        for &value in &newest {
            for &button in buttons {
                let result = press(button, value);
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

/// Reads digits back into a number. Crashes clearly if the number got too big for a `u64`.
fn read_number(digits: &str) -> u64 {
    digits
        .parse()
        .unwrap_or_else(|_| panic!("the display number {digits} is too big for a u64"))
}

/// Reads the microwave's buttons from the input, such as `[/3] [7] [*9] [0->1]`.
pub fn read_buttons(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|token| {
            let label = token
                .strip_prefix('[')
                .and_then(|rest| rest.strip_suffix(']'))
                .unwrap_or_else(|| panic!("expected a button like [7], got {token:?}"));
            Button::parse(label)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_every_kind_of_button() {
        assert_eq!(
            read_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]"),
            [
                Button::Append(9),
                Button::Multiply(9),
                Button::Divide(2),
                Button::Replace('1', '9'),
                Button::Octal,
                Button::Backspace,
            ]
        );
    }

    #[test]
    fn buttons_do_what_the_puzzle_says() {
        assert_eq!(Button::Append(3).press(0), 3);
        assert_eq!(Button::Append(3).press(3), 33);
        assert_eq!(Button::Multiply(11).press(0), 0);
        assert_eq!(Button::Multiply(11).press(123), 1353);
        assert_eq!(Button::Divide(7).press(118), 16);
        assert_eq!(Button::Divide(7).press(16), 2);
        assert_eq!(Button::Replace('1', '8').press(101), 808);
        assert_eq!(Button::Replace('0', '8').press(0), 8);
        assert_eq!(Button::Octal.press(123), 173);
        assert_eq!(Button::Octal.press(173), 255);
        assert_eq!(Button::Backspace.press(26), 2);
        assert_eq!(Button::Backspace.press(2), 0);
        assert_eq!(Button::Backspace.press(0), 0);
    }

    #[test]
    fn four_digit_screen_ignores_presses_that_would_go_past_9999() {
        assert_eq!(Button::Multiply(2).press_on_four_digit_screen(4096), 8192);
        assert_eq!(Button::Multiply(2).press_on_four_digit_screen(8192), 8192);
        assert_eq!(Button::Append(1).press_on_four_digit_screen(999), 9991);
        assert_eq!(Button::Append(1).press_on_four_digit_screen(9991), 9991);
    }

    #[test]
    #[should_panic(expected = "expected a button like [7]")]
    fn rejects_text_that_is_not_a_button() {
        read_buttons("[7] oops");
    }
}
