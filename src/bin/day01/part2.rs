use crate::ids::{Counts, multiply_ranked};

/// Multiply together the three least common IDs. IDs that never appear don't count.
pub fn solve(counts: &Counts) -> u64 {
    multiply_ranked(counts, |new, old| new < old)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::{EXAMPLE, count_ids};

    #[test]
    fn example() {
        assert_eq!(solve(&count_ids(EXAMPLE)), 193_050);
    }
}
