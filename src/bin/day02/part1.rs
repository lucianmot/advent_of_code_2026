use crate::colours::index;

/// Total distance the robot drives, starting on red. `program` must come from `colours::read_program`.
///
/// The total distance is the robot's final position on the endless track:
/// 6 for every lap it starts, plus where it ends up within the last lap.
pub fn solve(program: &[u8]) -> u64 {
    let Some(&last) = program.last() else {
        return 0; // no instructions, no distance
    };

    // A step starts a new lap when its colour isn't further along `roygbv` than the robot's current one.
    // After each step the robot stands on that step's colour, so "current" is just the previous letter.
    // The robot starts on red (0), so the first step only starts a lap if it's another red.
    let first_lap = u64::from(index(program[0]) == 0);
    let later_laps = program
        .windows(2)
        .filter(|pair| index(pair[1]) <= index(pair[0]))
        .count() as u64;

    6 * (first_lap + later_laps) + u64::from(index(last))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colours::read_program;

    /// The straightforward version: track the position and work out each step's distance.
    /// Kept as a reference to check the lap-counting version against.
    fn step_by_step(program: &[u8]) -> u64 {
        let mut position = 0;
        let mut total = 0;
        for &colour in program {
            let target = u64::from(index(colour));
            total += (target + 5 - position) % 6 + 1;
            position = target;
        }
        total
    }

    #[test]
    fn examples() {
        for (program, expected) in [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ] {
            let program = read_program(program);
            assert_eq!(solve(program), expected);
            assert_eq!(step_by_step(program), expected);
        }
    }

    #[test]
    fn matches_step_by_step_on_every_pair_of_colours() {
        // "rrroryrg..." contains every possible move from one colour to another.
        let all_pairs: String = "roygbv"
            .chars()
            .flat_map(|a| "roygbv".chars().flat_map(move |b| [a, b]))
            .collect();
        let program = read_program(&all_pairs);
        assert_eq!(solve(program), step_by_step(program));
    }

    #[test]
    fn empty_program_goes_nowhere() {
        assert_eq!(solve(read_program("")), 0);
    }
}
