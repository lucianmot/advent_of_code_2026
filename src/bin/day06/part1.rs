use std::collections::HashMap;

use crate::wiring::{Wiring, corners, distances_from};

/// The ID of the light exactly in the middle of the grid.
///
/// The four corners are the only lights with exactly 2 wires. The middle light is the one light
/// that's the same number of steps from all four corners: every other light is nearer to some
/// corner than to another.
pub fn solve(wiring: &Wiring) -> u32 {
    let from_corners: Vec<HashMap<u32, u32>> = corners(wiring)
        .iter()
        .map(|&corner| distances_from(wiring, corner))
        .collect();

    let mut middle = wiring.keys().copied().filter(|light| {
        let from_first_corner = from_corners[0][light];
        from_corners
            .iter()
            .all(|distances| distances[light] == from_first_corner)
    });
    let found = middle
        .next()
        .expect("a grid with an odd number of lights per side has a middle light");
    assert!(
        middle.next().is_none(),
        "only one light can be equally far from all four corners"
    );
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wiring::{EXAMPLE, read_wiring};

    #[test]
    fn example() {
        assert_eq!(solve(&read_wiring(EXAMPLE)), 6);
    }
}
