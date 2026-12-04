/// The colours the robot can step back to from red, furthest back first (r → v → b → g → y → o),
/// with how much it loses in total if that's the furthest colour it reaches.
const FURTHEST_BACK_FIRST: [(u8, u64); 5] = [(b'o', 5), (b'y', 4), (b'g', 3), (b'b', 2), (b'v', 1)];

/// Total distance when the program is rearranged so that every move goes as far as possible.
/// `program` must come from `colours::read_program`.
///
/// Every instruction is worth a full lap (6), except where the robot switches colour: it then
/// steps back to the nearest colour behind it that's still left, losing 1 for each colour it steps back.
/// It only ever steps backwards through r → v → b → g → y → o and never returns to a finished
/// colour, so the losses add up to how far back along that order the last colour present is.
///
/// The order of the letters doesn't matter, only which colours appear, so this looks for the
/// furthest-back colour first and stops at the first one it finds. Usually that's after a few letters.
pub fn solve(program: &[u8]) -> u64 {
    let total_loss = FURTHEST_BACK_FIRST
        .into_iter()
        .find(|&(colour, _)| program.contains(&colour))
        .map_or(0, |(_, loss)| loss); // only red, or nothing: no switches, nothing lost

    6 * program.len() as u64 - total_loss
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colours::{index, read_program};

    /// The rearranging done literally: at every step, use the remaining letter that moves furthest.
    /// Kept as a reference to check the formula against.
    fn greedy(program: &[u8]) -> u64 {
        let mut left = [0_u64; 6]; // letters left of each colour, by index
        for &colour in program {
            left[usize::from(index(colour))] += 1;
        }
        let mut position = 0; // start on red
        let mut total = 0;
        // Furthest first: the same colour (6), then 1 colour behind (5), then 2 behind (4), ...
        while let Some(back) = (0..6).find(|&back| left[(position + 6 - back) % 6] > 0) {
            position = (position + 6 - back) % 6;
            left[position] -= 1;
            total += 6 - back as u64;
        }
        total
    }

    #[test]
    fn examples() {
        for (program, expected) in [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            let program = read_program(program);
            assert_eq!(solve(program), expected);
            assert_eq!(greedy(program), expected);
        }
    }

    #[test]
    fn matches_greedy_for_every_mix_of_colours() {
        // Every non-empty combination of colours, with a different number of each colour.
        for mix in 1..64_u32 {
            let program: String = "roygbv"
                .chars()
                .enumerate()
                .filter(|&(i, _)| mix & (1 << i) != 0)
                .flat_map(|(i, colour)| std::iter::repeat_n(colour, i + 1))
                .collect();
            let bytes = read_program(&program);
            assert_eq!(solve(bytes), greedy(bytes), "program {program}");
        }
    }

    #[test]
    fn only_red_loses_nothing() {
        assert_eq!(solve(read_program("rrr")), 18);
    }

    #[test]
    fn empty_program_goes_nowhere() {
        assert_eq!(solve(read_program("")), 0);
    }
}
