use crate::forest::Forest;

/// Counts the squares, of any size, whose four corners are all trees.
///
/// Every square has a top edge: two trees in the same row, `size` columns apart.
/// Once the top edge is chosen, the bottom corners are fixed (same columns, `size` rows down),
/// so for each pair of trees in a row we only have to check two more squares.
pub fn solve(forest: &Forest) -> usize {
    let mut squares = 0;
    for row in 0..forest.height() {
        let columns = forest.tree_columns(row);
        for (i, &left) in columns.iter().enumerate() {
            // Pair `left` with every tree to its right, so each pair is counted once.
            for &right in &columns[i + 1..] {
                let size = right - left;
                if forest.is_tree(row + size, left) && forest.is_tree(row + size, right) {
                    squares += 1;
                }
            }
        }
    }
    squares
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Counts the squares in a map written one row per string.
    fn count(rows: &[&str]) -> usize {
        solve(&Forest::parse(&rows.join("\n")))
    }

    // `rustfmt::skip` stops the formatter squashing each map onto one line, so the maps stay readable.
    #[test]
    #[rustfmt::skip]
    fn examples_with_one_square() {
        assert_eq!(count(&[
            "#...#",
            ".....",
            ".....",
            ".....",
            "#...#",
        ]), 1);
        assert_eq!(count(&[
            ".#..#",
            ".....",
            ".....",
            ".#..#",
            ".....",
        ]), 1);
        assert_eq!(count(&[
            ".....",
            ".....",
            ".##..",
            ".##..",
            ".....",
        ]), 1);
        assert_eq!(count(&[
            "#.###",
            ".##.#",
            "##.##",
            ".#.#.",
            ".##.#",
        ]), 1);
    }

    #[test]
    #[rustfmt::skip]
    fn examples_with_two_squares() {
        assert_eq!(count(&[
            "#..#",
            ".##.",
            ".##.",
            "#..#",
        ]), 2);
        assert_eq!(count(&[
            "#...#",
            ".....",
            "..#.#",
            ".....",
            "#.#.#",
        ]), 2);
        assert_eq!(count(&[
            "#...#..",
            ".......",
            "..#...#",
            ".......",
            "#...#..",
            ".......",
            "..#...#",
        ]), 2);
        assert_eq!(count(&[
            ".##..",
            ".##.#",
            ".....",
            "#.##.",
            "..##.",
        ]), 2);
    }

    #[test]
    #[rustfmt::skip]
    fn example_with_four_small_and_one_large() {
        assert_eq!(count(&[
            "#.#.#",
            ".....",
            "#.#.#",
            ".....",
            "#.#.#",
        ]), 5);
    }

    #[test]
    #[rustfmt::skip]
    fn example_full_of_trees() {
        assert_eq!(count(&[
            "#####",
            "#####",
            "#####",
            "#####",
            "#####",
        ]), 30);
    }
}
