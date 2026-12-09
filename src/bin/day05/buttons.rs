//! Shared by both parts: the microwave's buttons, reading them, and what each one does.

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
    /// `[A->B]`: replaces every digit A with the digit B (both 0 to 9).
    Replace(u64, u64),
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
        let digit = |text: &str| -> u64 {
            match text.chars().collect::<Vec<_>>()[..] {
                // The digit characters '0' to '9' come one after another, so '7' - '0' is 7.
                [single] if single.is_ascii_digit() => u64::from(single) - u64::from('0'),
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
    /// Everything is plain arithmetic: no turning the number into text and back.
    pub fn press(self, value: u64) -> u64 {
        match self {
            Button::Append(a) => {
                if value == 0 {
                    a
                } else {
                    // Shift `value` left by as many digits as `a` has, then add `a` into the gap:
                    // 12 then [34] is 12 × 100 + 34 = 1234.
                    value * 10_u64.pow(digit_count(a)) + a
                }
            }
            Button::Multiply(a) => value * a,
            Button::Divide(a) => value / a,
            Button::Replace(from, to) => {
                // Rebuild the number one digit at a time, from the right, swapping `from` for `to`.
                // It's a `loop` and not a `while`, so that 0 still has its one digit looked at.
                let mut rest = value;
                let mut place = 1; // what the current digit is worth: 1, 10, 100, ...
                let mut result = 0;
                loop {
                    let digit = rest % 10;
                    let new_digit = if digit == from { to } else { digit };
                    result += new_digit * place;
                    rest /= 10;
                    if rest == 0 {
                        break result; // a `loop` can hand back a value when it ends
                    }
                    place *= 10;
                }
            }
            Button::Octal => {
                // Take base-8 digits off the right of the number, and lay them down as decimal digits.
                let mut rest = value;
                let mut place = 1;
                let mut result = 0;
                while rest > 0 {
                    result += (rest % 8) * place;
                    rest /= 8;
                    place *= 10;
                }
                result
            }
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

/// How many digits `number` has when written out. 0 has one digit.
fn digit_count(number: u64) -> u32 {
    // `ilog10` is the power of 10 just below the number (999 → 2), so the digit count is one more.
    // There's no power of 10 below 0, so it gives `None` there.
    number.checked_ilog10().map_or(1, |power| power + 1)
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

    /// The first version of `press`: write the number out as text, change the text, read it back.
    /// Kept as a reference to check the arithmetic version against.
    fn press_by_text(button: Button, value: u64) -> u64 {
        let digits = match button {
            Button::Append(a) => format!("{value}{a}"),
            Button::Replace(from, to) => value
                .to_string()
                .replace(&from.to_string(), &to.to_string()),
            Button::Octal => format!("{value:o}"),
            // The other buttons never used text.
            other => return other.press(value),
        };
        digits.parse().expect("fits in a u64")
    }

    #[test]
    fn arithmetic_matches_text_for_every_number_up_to_99_999() {
        let buttons = [
            Button::Append(0),
            Button::Append(7),
            Button::Append(12),
            Button::Replace(0, 1),
            Button::Replace(1, 9),
            Button::Replace(9, 0),
            Button::Octal,
        ];
        for button in buttons {
            for value in 0..=99_999 {
                assert_eq!(
                    button.press(value),
                    press_by_text(button, value),
                    "{button:?} on {value}"
                );
            }
        }
    }

    #[test]
    fn reads_every_kind_of_button() {
        assert_eq!(
            read_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]"),
            [
                Button::Append(9),
                Button::Multiply(9),
                Button::Divide(2),
                Button::Replace(1, 9),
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
        assert_eq!(Button::Replace(1, 8).press(101), 808);
        assert_eq!(Button::Replace(0, 8).press(0), 8);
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
