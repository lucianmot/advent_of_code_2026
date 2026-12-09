use crate::wiring::Grid;

/// A light and the (x, y) coordinates it has to end up at.
type Anchor = (usize, (i64, i64));

/// Where lights 1, 2 and 3 have to go, from the puzzle.
const ANCHORS: [Anchor; 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

/// The coordinates of light 2026 once the grid is turned the right way, written as `x,y`.
pub fn solve(grid: &Grid) -> String {
    let (x, y) = coordinates_of(grid, 2026, ANCHORS);
    format!("{x},{y}")
}

/// One way to turn (and maybe flip) the grid: takes a grid position (row, col), gives where it goes.
type Orientation = fn(i64, i64) -> (i64, i64);

/// The 8 ways to turn and flip a square grid.
const ORIENTATIONS: [Orientation; 8] = [
    // turned by 0°, 90°, 180° and 270°
    |row, col| (row, col),
    |row, col| (col, -row),
    |row, col| (-row, -col),
    |row, col| (-col, row),
    // flipped over, then turned the same four ways
    |row, col| (row, -col),
    |row, col| (-col, -row),
    |row, col| (-row, col),
    |row, col| (col, row),
];

/// Where `target` ends up once the grid is turned, flipped and shifted so every anchor light lands
/// on its coordinates.
///
/// For each of the 8 orientations: turn our grid that way, shift it so the first anchor lands on
/// its spot, then check the other anchors land on theirs too. Exactly one orientation fits.
fn coordinates_of(grid: &Grid, target: usize, anchors: [Anchor; 3]) -> (i64, i64) {
    let (first_light, (first_x, first_y)) = anchors[0];

    let mut fitting = ORIENTATIONS.iter().filter_map(|turn| {
        // Where a light lands with this orientation, before shifting.
        let turned = |light: usize| {
            let (row, col) = grid.spot(light);
            turn(row, col)
        };
        // The shift that puts the first anchor exactly on its spot.
        let (turned_x, turned_y) = turned(first_light);
        let (shift_x, shift_y) = (first_x - turned_x, first_y - turned_y);
        let place = |light: usize| {
            let (x, y) = turned(light);
            (x + shift_x, y + shift_y)
        };

        let all_anchors_fit = anchors.iter().all(|&(light, spot)| place(light) == spot);
        // `then` turns true into `Some(...)` and false into `None`; `filter_map` keeps only the `Some`s.
        all_anchors_fit.then(|| place(target))
    });

    let found = fitting
        .next()
        .expect("one orientation should put every anchor in place");
    assert!(
        fitting.next().is_none(),
        "the anchors should fit exactly one orientation"
    );
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wiring::{EXAMPLE, Wiring, made_up_manual};

    #[test]
    fn example() {
        // The example's own anchors: 1 at 11,20, 2 at 10,22 and 3 at 12,20 put light 7 at 12,22.
        let anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
        let grid = Grid::lay_out(&Wiring::read(EXAMPLE));
        assert_eq!(coordinates_of(&grid, 7, anchors), (12, 22));
    }

    #[test]
    fn finds_the_true_coordinates_on_a_made_up_grid() {
        // Place the made-up grid turned a quarter and shifted: (row, col) goes to (100 - col, 50 + row).
        let (manual, layout) = made_up_manual(9);
        let truth = |row: usize, col: usize| {
            let signed = |n: usize| i64::try_from(n).expect("small");
            (100 - signed(col), 50 + signed(row))
        };
        let anchors = [
            (layout[0][3], truth(0, 3)),
            (layout[5][1], truth(5, 1)),
            (layout[7][7], truth(7, 7)),
        ];
        let grid = Grid::lay_out(&Wiring::read(&manual));
        assert_eq!(coordinates_of(&grid, layout[2][6], anchors), truth(2, 6));
    }
}
