use crate::ids::{multiply_ranked, Counts};

/// Multiply together the three most common IDs.
pub fn solve(counts: &Counts) -> u64 {
    multiply_ranked(counts, |new, old| new > old)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::{count_ids, EXAMPLE};

    #[test]
    fn example() {
        assert_eq!(solve(&count_ids(EXAMPLE)), 186276);
    }
}
