//! Shared by both parts: the map of trees.

/// The map: which squares hold a tree.
pub struct Forest {
    /// `trees[row][col]` is true when that square holds a tree.
    trees: Vec<Vec<bool>>,
}

impl Forest {
    /// Reads the map: `#` is a tree, `.` is open ground.
    pub fn parse(input: &str) -> Self {
        let trees = input
            .lines()
            .map(|line| {
                line.bytes()
                    .map(|square| match square {
                        b'#' => true,
                        b'.' => false,
                        _ => panic!("unexpected character {:?} in map", square as char),
                    })
                    .collect()
            })
            .collect();
        Forest { trees }
    }

    /// How many rows the map has.
    pub fn height(&self) -> usize {
        self.trees.len()
    }

    /// How many columns the map has.
    pub fn width(&self) -> usize {
        self.trees.first().map_or(0, Vec::len)
    }

    /// Whether there's a tree at (`row`, `col`). Anywhere off the map has no tree.
    pub fn is_tree(&self, row: usize, col: usize) -> bool {
        self.trees
            .get(row)
            .and_then(|squares| squares.get(col))
            .copied()
            .unwrap_or(false)
    }

    /// The columns of every tree in one row, from left to right.
    pub fn tree_columns(&self, row: usize) -> Vec<usize> {
        self.trees[row]
            .iter()
            .enumerate()
            .filter(|&(_, &is_tree)| is_tree)
            .map(|(col, _)| col)
            .collect()
    }

    /// The position (row, column) of every tree: row by row from the top, left to right within a row.
    /// Only the tests use this now, so `cfg(test)` leaves it out of the real program.
    #[cfg(test)]
    pub fn tree_positions(&self) -> Vec<(usize, usize)> {
        (0..self.height())
            .flat_map(|row| {
                self.tree_columns(row)
                    .into_iter()
                    .map(move |col| (row, col))
            })
            .collect()
    }
}
