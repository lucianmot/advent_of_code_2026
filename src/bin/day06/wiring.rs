//! Shared by both parts: the wires between the lights, and laying the lights out as a grid.

/// For each light, the lights it's wired to.
///
/// A light has at most 4 wires (up, down, left, right), so instead of a separate list per light,
/// every light ID gets 4 fixed slots plus a count of how many are in use. The IDs are small
/// (up to about 2,000), so they're used directly as positions in these lists, like day 1's counts.
pub struct Wiring {
    /// `slots[light]`: the lights wired to it. Only the first `counts[light]` slots are used.
    slots: Vec<[usize; 4]>,
    /// `counts[light]`: how many wires the light has. 0 means that ID isn't a light.
    counts: Vec<u8>,
}

impl Wiring {
    /// Reads the manual digit by digit, like day 1. Each line is a light, a dash, then the lights
    /// it's wired to, such as `5-7,6,2`. Every wire is listed only once, from one of its ends,
    /// so each one is added in both directions.
    pub fn read(input: &str) -> Self {
        let mut wiring = Wiring {
            slots: Vec::new(),
            counts: Vec::new(),
        };
        let mut light = 0; // the light the current line is about
        let mut id = 0; // the ID being read
        let mut reading = false; // whether `id` has any digits yet
        for &byte in input.as_bytes() {
            match byte {
                b'0'..=b'9' => {
                    id = id * 10 + usize::from(byte - b'0');
                    reading = true;
                }
                b'-' => {
                    light = id;
                    id = 0;
                    reading = false;
                }
                b',' | b'\n' => {
                    if reading {
                        wiring.connect(light, id);
                    }
                    id = 0;
                    reading = false;
                }
                b'\r' => {}
                _ => panic!("unexpected character {:?} in the manual", byte as char),
            }
        }
        if reading {
            wiring.connect(light, id); // the last line had no newline after it
        }
        wiring
    }

    /// Adds a wire between two lights, in both directions.
    fn connect(&mut self, a: usize, b: usize) {
        self.add_neighbour(a, b);
        self.add_neighbour(b, a);
    }

    fn add_neighbour(&mut self, light: usize, neighbour: usize) {
        if light >= self.counts.len() {
            // Make room up to this ID. The IDs in between start with no wires.
            self.slots.resize(light + 1, [0; 4]);
            self.counts.resize(light + 1, 0);
        }
        let used = usize::from(self.counts[light]);
        assert!(
            used < 4,
            "light {light} has more than 4 wires, so this isn't a square grid"
        );
        self.slots[light][used] = neighbour;
        self.counts[light] += 1;
    }

    /// The lights wired to `light`. Empty for an ID that isn't a light.
    pub fn neighbours(&self, light: usize) -> &[usize] {
        &self.slots[light][..usize::from(self.counts[light])]
    }

    /// Every light ID is below this.
    pub fn id_limit(&self) -> usize {
        self.counts.len()
    }
}

/// The lights laid out as a square grid, with one corner at the top left.
/// Which way the grid faces is our own arbitrary choice; part 2 turns it the right way afterwards.
pub struct Grid {
    /// `rows[row][col]`: the light at that spot.
    pub rows: Vec<Vec<usize>>,
    /// `spots[light]`: that light's (row, column). Only meaningful for real light IDs.
    spots: Vec<(usize, usize)>,
}

impl Grid {
    /// Lays the lights out one row at a time, without any searching:
    /// - The top row starts at a corner (the only lights with 2 wires), then keeps stepping to a
    ///   neighbour on the edge of the grid (fewer than 4 wires) that isn't placed yet, until it
    ///   reaches the next corner.
    /// - In every row after that, the light below each light is its only neighbour that isn't
    ///   placed yet: the lights above it and to either side are all in rows already laid out.
    pub fn lay_out(wiring: &Wiring) -> Self {
        let wires = |light: usize| wiring.neighbours(light).len();
        let mut placed = vec![false; wiring.id_limit()];

        let corner = (0..wiring.id_limit())
            .find(|&light| wires(light) == 2)
            .expect("a square grid has corners");
        placed[corner] = true;
        let mut top_row = vec![corner];
        loop {
            let last = *top_row.last().expect("the top row starts with a corner");
            let next = wiring
                .neighbours(last)
                .iter()
                .copied()
                .find(|&neighbour| !placed[neighbour] && wires(neighbour) < 4)
                .expect("the edge of the grid leads to the next corner");
            placed[next] = true;
            top_row.push(next);
            if wires(next) == 2 {
                break; // reached the next corner
            }
        }

        // A square grid has as many rows as the top row has lights.
        let mut rows = vec![top_row];
        while rows.len() < rows[0].len() {
            let above = &rows[rows.len() - 1];
            let below: Vec<usize> = above
                .iter()
                .map(|&light| {
                    wiring
                        .neighbours(light)
                        .iter()
                        .copied()
                        .find(|&neighbour| !placed[neighbour])
                        .expect("every light above the bottom row has a light below it")
                })
                .collect();
            for &light in &below {
                placed[light] = true;
            }
            rows.push(below);
        }

        let mut spots = vec![(0, 0); wiring.id_limit()];
        for (row, lights) in rows.iter().enumerate() {
            for (col, &light) in lights.iter().enumerate() {
                spots[light] = (row, col);
            }
        }
        Grid { rows, spots }
    }

    /// Where `light` sits, as (row, column). Signed, so that part 2 can turn the grid around.
    pub fn spot(&self, light: usize) -> (i64, i64) {
        let (row, col) = self.spots[light];
        let signed = |n: usize| i64::try_from(n).expect("a grid position fits in i64");
        (signed(row), signed(col))
    }
}

#[cfg(test)]
pub const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

/// A made-up manual for a `side` × `side` grid with scrambled IDs, plus the true layout.
#[cfg(test)]
pub fn made_up_manual(side: usize) -> (String, Vec<Vec<usize>>) {
    // Multiplying by 31, which shares no factor with side × side here, scrambles the IDs without repeats.
    let id = |row: usize, col: usize| (row * side + col) * 31 % (side * side) + 1;
    let layout = (0..side)
        .map(|row| (0..side).map(|col| id(row, col)).collect())
        .collect();
    // One line per light, listing its wires to the right and downwards, so each wire is listed once.
    let mut lines = Vec::new();
    for row in 0..side {
        for col in 0..side {
            let mut others = Vec::new();
            if col + 1 < side {
                others.push(id(row, col + 1).to_string());
            }
            if row + 1 < side {
                others.push(id(row + 1, col).to_string());
            }
            if !others.is_empty() {
                lines.push(format!("{}-{}", id(row, col), others.join(",")));
            }
        }
    }
    (lines.join("\n"), layout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_every_wire_in_both_directions() {
        let wiring = Wiring::read(EXAMPLE);
        // Light 8 comes up in three lines, "7-8", "6-9,8" and "8-3", but only the last one starts with it.
        // Its wires to 7 and 6 are only there because every wire is added in both directions.
        let mut wired_to_8 = wiring.neighbours(8).to_vec();
        wired_to_8.sort_unstable();
        assert_eq!(wired_to_8, [3, 6, 7]);
        assert_eq!(wiring.neighbours(0), []); // there's no light 0
    }

    #[test]
    fn lays_out_the_example() {
        let grid = Grid::lay_out(&Wiring::read(EXAMPLE));
        assert_eq!(grid.rows.len(), 3);
        assert_eq!(grid.rows[1][1], 6); // the middle stays the middle, however the grid is turned
    }

    #[test]
    fn lays_out_a_made_up_grid_correctly() {
        let (manual, layout) = made_up_manual(9);
        let wiring = Wiring::read(&manual);
        let grid = Grid::lay_out(&wiring);

        // Every light is placed exactly once.
        let mut placed = grid.rows.concat();
        placed.sort_unstable();
        assert_eq!(placed, (1..=81).collect::<Vec<_>>());

        // Our layout may be turned or flipped compared with the made-up one,
        // but every wire must still be exactly one step long.
        for light in 1..=81 {
            for &other in wiring.neighbours(light) {
                let ((row_a, col_a), (row_b, col_b)) = (grid.spot(light), grid.spot(other));
                assert_eq!((row_a - row_b).abs() + (col_a - col_b).abs(), 1);
            }
        }
        assert_eq!(grid.rows[4][4], layout[4][4]);
    }
}
