//! Shared by both parts: reading the barcodes, and finding the shortest pattern that prints one.

/// The barcodes, one per line, as bytes, after checking that every character is a colour or `?`.
pub fn read_barcodes(input: &str) -> Vec<&[u8]> {
    input
        .lines()
        .map(|line| {
            let barcode = line.as_bytes();
            let is_valid = |&character: &u8| {
                matches!(character, b'r' | b'o' | b'y' | b'g' | b'b' | b'v' | b'?')
            };
            if let Some(&bad) = barcode.iter().find(|character| !is_valid(character)) {
                panic!("unexpected character {:?} in barcode {line:?}", bad as char);
            }
            barcode
        })
        .collect()
}

/// The shortest pattern that, repeated and cut off, matches every known colour in the barcode.
///
/// Two positions are printed by the same slot of a pattern exactly when they're a multiple of the
/// pattern's length apart. So a length works when none of its multiples is a *clashing shift*:
/// a distance at which some known colour has a different known colour that far further along.
///
/// Many lengths share multiples (6 is a multiple of 1, 2, 3 and 6), so each shift's answer is
/// worked out once and remembered. A pattern as long as the barcode always works, because it
/// has no multiples inside the barcode to check, so there's always an answer.
pub fn fewest_instructions(barcode: &[u8]) -> usize {
    // remembered[shift]: `None` until worked out, then whether that shift clashes.
    let mut remembered: Vec<Option<bool>> = vec![None; barcode.len()];
    let mut clashes =
        |shift: usize| *remembered[shift].get_or_insert_with(|| is_clashing_shift(barcode, shift));

    (1..=barcode.len())
        .find(|&length| {
            // length, 2 × length, 3 × length, ... up to the end of the barcode
            let mut multiples = (length..barcode.len()).step_by(length);
            multiples.all(|shift| !clashes(shift))
        })
        .unwrap_or(0) // an empty barcode needs no instructions
}

/// Whether some known colour has a different known colour exactly `shift` positions further along.
/// It lines the barcode up against itself, moved along by `shift`, and compares them position by position.
fn is_clashing_shift(barcode: &[u8], shift: usize) -> bool {
    let clash = |here: u8, later: u8| here != b'?' && later != b'?' && here != later;
    // Compared in blocks of 64 positions, with no early exit inside a block: that lets the compiler
    // use SIMD instructions that compare many positions at once. It still stops at the first block
    // with a clash. That's why the `fold` uses `|` and not `||`: `||` would stop at the first clash
    // inside the block, and the compiler could no longer compare the positions all at once.
    barcode
        .chunks(64)
        .zip(barcode[shift..].chunks(64))
        .any(|(here, later)| {
            here.iter()
                .zip(later)
                .fold(false, |found, (&x, &y)| found | clash(x, y))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first version: fill in the colour each slot must print, and look for a slot that
    /// would need two different colours. Kept as a reference to check the clashing-shift version.
    fn fewest_by_slots(barcode: &[u8]) -> usize {
        (1..=barcode.len())
            .find(|&length| fits(barcode, length))
            .unwrap_or(0)
    }

    /// Whether a pattern of `length` instructions can print this barcode.
    /// Position `i` is printed by slot `i % length`, so the known colours in one slot must agree.
    fn fits(barcode: &[u8], length: usize) -> bool {
        // The colour each slot has to print, once we've seen one. `None` means "not known yet".
        let mut slot_colours: Vec<Option<u8>> = vec![None; length];
        for (i, &colour) in barcode.iter().enumerate() {
            if colour == b'?' {
                continue; // unreadable: any colour will do
            }
            let slot = i % length;
            match slot_colours[slot] {
                None => slot_colours[slot] = Some(colour), // the first known colour for this slot
                Some(seen) if seen != colour => return false, // two different colours, one slot: clash
                Some(_) => {}                                 // the same colour again: fine
            }
        }
        true
    }

    #[test]
    fn reads_one_barcode_per_line() {
        assert_eq!(read_barcodes("r?b\n???\n"), [b"r?b", b"???"]);
    }

    #[test]
    #[should_panic(expected = "unexpected character 'x'")]
    fn rejects_unknown_characters() {
        read_barcodes("r?b\nrxb");
    }

    #[test]
    fn examples() {
        for (barcode, expected) in [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ] {
            assert_eq!(
                fewest_instructions(barcode.as_bytes()),
                expected,
                "barcode {barcode}"
            );
            assert_eq!(fewest_by_slots(barcode.as_bytes()), expected);
        }
    }

    #[test]
    fn length_four_does_not_fit_o_v_y() {
        // Slot 3 would have to print both `v` (position 3) and `y` (position 7): 4 places apart.
        assert!(!fits(b"o??v???y", 4));
        assert!(is_clashing_shift(b"o??v???y", 4));
        // A length of 5 only has the shift 5 inside the barcode, and that one doesn't clash.
        assert!(fits(b"o??v???y", 5));
        assert!(!is_clashing_shift(b"o??v???y", 5));
    }

    #[test]
    fn matches_the_slot_version_on_random_barcodes() {
        // A simple pseudo-random number generator, so the test checks the same barcodes every time.
        let mut state = 1_u64;
        let mut random = |below: usize| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            usize::try_from(state >> 33).expect("fits in usize") % below
        };
        for _ in 0..300 {
            // A random pattern repeated over a random length, then about 2 in 3 colours hidden behind `?`.
            let pattern: Vec<u8> = (0..=random(40)).map(|_| b"roygbv"[random(6)]).collect();
            let length = 1 + random(300);
            let barcode: Vec<u8> = (0..length)
                .map(|i| {
                    if random(3) == 0 {
                        pattern[i % pattern.len()]
                    } else {
                        b'?'
                    }
                })
                .collect();
            assert_eq!(
                fewest_instructions(&barcode),
                fewest_by_slots(&barcode),
                "barcode {}",
                String::from_utf8_lossy(&barcode)
            );
        }
    }
}
