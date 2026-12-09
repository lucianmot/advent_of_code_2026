use crate::wiring::Grid;

/// The ID of the light exactly in the middle of the grid. With the grid laid out, that's just
/// the middle row's middle light, whichever way the grid happens to face.
pub fn solve(grid: &Grid) -> usize {
    let side = grid.rows.len();
    assert!(
        side % 2 == 1,
        "only a grid with an odd number of lights per side has a middle light"
    );
    grid.rows[side / 2][side / 2]
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::wiring::{EXAMPLE, Wiring, made_up_manual};

    /// The first version: the middle is the one light the same number of steps from all four
    /// corners, measured by breadth-first search. Kept as a reference for the laid-out grid.
    fn middle_by_corner_distances(wiring: &Wiring) -> usize {
        let distances_from = |start: usize| {
            let mut distances = HashMap::from([(start, 0)]);
            let mut newest = vec![start];
            let mut steps = 0;
            while !newest.is_empty() {
                steps += 1;
                let mut next = Vec::new();
                for light in newest {
                    for &neighbour in wiring.neighbours(light) {
                        if let std::collections::hash_map::Entry::Vacant(spot) =
                            distances.entry(neighbour)
                        {
                            spot.insert(steps);
                            next.push(neighbour);
                        }
                    }
                }
                newest = next;
            }
            distances
        };
        let lights: Vec<usize> = (0..wiring.id_limit())
            .filter(|&light| !wiring.neighbours(light).is_empty())
            .collect();
        let from_corners: Vec<HashMap<usize, u32>> = lights
            .iter()
            .filter(|&&light| wiring.neighbours(light).len() == 2)
            .map(|&corner| distances_from(corner))
            .collect();
        lights
            .into_iter()
            .find(|light| {
                from_corners
                    .iter()
                    .all(|distances| distances[light] == from_corners[0][light])
            })
            .expect("there is a middle light")
    }

    #[test]
    fn example() {
        assert_eq!(solve(&Grid::lay_out(&Wiring::read(EXAMPLE))), 6);
    }

    #[test]
    fn matches_corner_distances_on_a_made_up_grid() {
        let (manual, _) = made_up_manual(9);
        let wiring = Wiring::read(&manual);
        assert_eq!(
            solve(&Grid::lay_out(&wiring)),
            middle_by_corner_distances(&wiring)
        );
    }
}
