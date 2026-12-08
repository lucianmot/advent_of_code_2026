use crate::forest::Forest;

/// Counts the squares, at any rotation, whose four corners are all trees.
///
/// Any two trees A and B can be one side of a square. Think of that side as an arrow from A to B.
/// Turning the arrow 90° gives the square's next side, so following the turned arrow from B and
/// from A lands on the other two corners, C and D. If the arrow goes `down` rows and `right`
/// columns, the turned arrow goes `right` rows down and `down` columns left.
///
/// A square has four sides, so to count it once we only use the side whose arrow points right
/// (level or downwards). Every square has exactly one side like that.
/// Part 1's squares are the special case where that arrow is level (`down` is 0).
///
/// To stay fast, we only try the B trees whose other two corners can still land on the map:
/// - D is `down` columns left of A, so `down` can be at most `col_a`;
/// - C is `right` rows below B, so `right` can be at most the number of rows below B.
pub fn solve(forest: &Forest) -> usize {
    let height = forest.height();
    let columns: Vec<Vec<usize>> = (0..height).map(|row| forest.tree_columns(row)).collect();
    let first_tree_from: Vec<Vec<usize>> = columns
        .iter()
        .map(|row_columns| first_tree_from_each_column(row_columns, forest.width()))
        .collect();

    let mut squares = 0;
    for (row_a, row_a_columns) in columns.iter().enumerate() {
        for &col_a in row_a_columns {
            // B is level with A or below it, but at most `col_a` rows below.
            let last_row_b = (row_a + col_a).min(height - 1);
            for row_b in row_a..=last_row_b {
                let down = row_b - row_a;
                let max_right = height - 1 - row_b;

                // The trees in B's row that are to the right of A, from left to right.
                let start = first_tree_from[row_b][col_a + 1];
                for &col_b in &columns[row_b][start..] {
                    let right = col_b - col_a;
                    if right > max_right {
                        break; // C would be below the map, and every tree further right is worse
                    }
                    // The turned arrow goes `right` rows down and `down` columns left, from A to D and from B to C.
                    // `&` instead of `&&`: always check both corners, then add 1 or 0. With so few trees,
                    // the CPU can't guess when `&&` will stop early, and every wrong guess costs time.
                    let both_trees = forest.is_tree(row_a + right, col_a - down)
                        & forest.is_tree(row_b + right, col_b - down);
                    squares += usize::from(both_trees);
                }
            }
        }
    }
    squares
}

/// For one row's tree columns (left to right), works out for every column 0..=`width`
/// where in that list the trees at that column or further right begin.
/// It's a lookup table, so `solve` doesn't have to search the list each time.
fn first_tree_from_each_column(columns: &[usize], width: usize) -> Vec<usize> {
    let mut index = 0;
    (0..=width)
        .map(|col| {
            // Step past the trees to the left of this column.
            while index < columns.len() && columns[index] < col {
                index += 1;
            }
            index
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Counts the squares in a map written one row per string.
    fn count(rows: &[&str]) -> usize {
        solve(&Forest::parse(&rows.join("\n")))
    }

    /// The slow, obvious version: try every ordered pair of trees as a side, always turning the
    /// same way. Each square is found once from each of its 4 sides, so divide by 4.
    /// Kept as a reference to check the "only arrows pointing right" shortcut against.
    fn every_side_of_every_square(forest: &Forest) -> usize {
        let signed = |n: usize| i64::try_from(n).expect("map fits in i64");
        let is_tree = |row: i64, col: i64| match (usize::try_from(row), usize::try_from(col)) {
            (Ok(row), Ok(col)) => forest.is_tree(row, col),
            _ => false, // negative: off the top or left of the map
        };
        let trees: Vec<(i64, i64)> = forest
            .tree_positions()
            .into_iter()
            .map(|(row, col)| (signed(row), signed(col)))
            .collect();

        let mut sides = 0;
        for &(row_a, col_a) in &trees {
            for &(row_b, col_b) in &trees {
                let (down, right) = (row_b - row_a, col_b - col_a);
                if (down, right) != (0, 0)
                    && is_tree(row_a + right, col_a - down)
                    && is_tree(row_b + right, col_b - down)
                {
                    sides += 1;
                }
            }
        }
        assert_eq!(
            sides % 4,
            0,
            "every square should be found from exactly 4 sides"
        );
        sides / 4
    }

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
            ".#...",
            "....#",
            ".....",
            "#....",
            "...#.",
        ]), 1);
        assert_eq!(count(&[
            "..#..",
            ".....",
            "#...#",
            ".....",
            "..#..",
        ]), 1);
        assert_eq!(count(&[
            "....#..",
            ".......",
            "#......",
            ".......",
            "......#",
            ".......",
            "..#....",
        ]), 1);
    }

    #[test]
    #[rustfmt::skip]
    fn examples_with_six_squares() {
        assert_eq!(count(&[
            "#..#..#",
            ".......",
            ".......",
            "#..#..#",
            ".......",
            ".......",
            "#..#..#",
        ]), 6);
        assert_eq!(count(&[
            "..#....",
            "....#..",
            ".#....#",
            "...#...",
            "#....#.",
            "..#....",
            "....#..",
        ]), 6);
    }

    #[test]
    #[rustfmt::skip]
    fn example_with_five_squares() {
        assert_eq!(count(&[
            "#.###",
            ".##.#",
            "##.##",
            ".#.#.",
            ".##.#",
        ]), 5);
    }

    #[test]
    fn example_full_of_trees() {
        assert_eq!(count(&["#######"; 7]), 196);
    }

    #[test]
    fn matches_the_slow_version_on_scrambled_maps() {
        // A few made-up 25×25 maps with roughly one tree in three squares, from a simple
        // pseudo-random number generator so the test gives the same maps every time.
        for seed in 1..=5_u64 {
            let mut state = seed;
            let map: String = (0..25)
                .map(|_| {
                    (0..25)
                        .map(|_| {
                            state = state
                                .wrapping_mul(6_364_136_223_846_793_005)
                                .wrapping_add(1);
                            if (state >> 33) % 3 == 0 { '#' } else { '.' }
                        })
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
                .join("\n");
            let forest = Forest::parse(&map);
            assert_eq!(
                solve(&forest),
                every_side_of_every_square(&forest),
                "seed {seed}"
            );
        }
    }
}
