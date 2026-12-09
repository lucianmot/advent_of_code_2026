//! Shared by both parts: the wires between the lights, and how far apart lights are along them.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

/// For each light (by ID), the lights it's wired to.
pub type Wiring = HashMap<u32, Vec<u32>>;

/// Reads the manual: each line is a light, a dash, then the lights it's wired to, such as `5-7,6,2`.
/// Every wire is listed only once, from one of its ends, so each one is added in both directions.
pub fn read_wiring(input: &str) -> Wiring {
    let mut wiring = Wiring::new();
    for line in input.lines() {
        let (light, others) = line
            .split_once('-')
            .unwrap_or_else(|| panic!("expected a light, a dash, then lights, got {line:?}"));
        let light = read_id(light);
        for other in others.split(',') {
            let other = read_id(other);
            // `or_default` starts an empty list the first time a light comes up.
            wiring.entry(light).or_default().push(other);
            wiring.entry(other).or_default().push(light);
        }
    }
    wiring
}

fn read_id(text: &str) -> u32 {
    text.parse()
        .unwrap_or_else(|_| panic!("expected a light ID, got {text:?}"))
}

/// How many steps along the wires every light is from `start`.
///
/// Breadth-first search, like day 5: `newest` holds the lights first reached with the previous
/// step, and only those get their neighbours checked. Lights are reached in order of distance,
/// so the first time we reach a light is also the shortest way there.
pub fn distances_from(wiring: &Wiring, start: u32) -> HashMap<u32, u32> {
    let mut distances = HashMap::from([(start, 0)]);
    let mut newest = vec![start];
    let mut steps = 0;
    while !newest.is_empty() {
        steps += 1;
        let mut next = Vec::new();
        for light in newest {
            for &neighbour in &wiring[&light] {
                // `entry` gives the spot for that key: `Vacant` if it's not in the map yet,
                // `Occupied` if it is. Only a light we haven't reached yet gets a distance.
                if let Entry::Vacant(spot) = distances.entry(neighbour) {
                    spot.insert(steps);
                    next.push(neighbour);
                }
            }
        }
        newest = next;
    }
    distances
}

/// The four corner lights: the only lights with exactly 2 wires. Sorted, so every run picks the same order.
pub fn corners(wiring: &Wiring) -> Vec<u32> {
    let mut corners: Vec<u32> = wiring
        .iter()
        .filter(|(_, wires)| wires.len() == 2)
        .map(|(&light, _)| light)
        .collect();
    assert_eq!(corners.len(), 4, "a square grid has exactly 4 corners");
    corners.sort_unstable();
    corners
}

/// A grid position (row, column) for every light, with one corner as (0, 0).
/// Which corner goes where is our own arbitrary choice; part 2 turns the grid the right way afterwards.
///
/// Two neighbouring corners pin down every light. A light at (row, col) is `row + col` steps from
/// the corner at (0, 0), and `row + (last - col)` steps from the corner at (0, last), where `last`
/// is the last row or column number. Adding and subtracting those two distances gives back
/// `row` and `col`.
pub fn grid_positions(wiring: &Wiring) -> HashMap<u32, (i64, i64)> {
    let corners = corners(wiring);
    let top_left = corners[0];
    let from_top_left = distances_from(wiring, top_left);

    // The two corners next to the top-left one are `last` steps away; the opposite one is twice that.
    let last = corners[1..]
        .iter()
        .map(|corner| from_top_left[corner])
        .min()
        .expect("there are other corners");
    let top_right = *corners[1..]
        .iter()
        .find(|corner| from_top_left[*corner] == last)
        .expect("one of the other corners is that far away");
    let from_top_right = distances_from(wiring, top_right);

    let last = i64::from(last);
    wiring
        .keys()
        .map(|&light| {
            let a = i64::from(from_top_left[&light]); // row + col
            let b = i64::from(from_top_right[&light]); // row + last - col
            // a + b = 2 × row + last, so:
            let row = (a + b - last) / 2;
            let col = a - row;
            (light, (row, col))
        })
        .collect()
}

#[cfg(test)]
pub const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_every_wire_in_both_directions() {
        let wiring = read_wiring(EXAMPLE);
        // Light 8 comes up in three lines, "7-8", "6-9,8" and "8-3", but only the last one starts with it.
        // Its wires to 7 and 6 are only there because every wire is added in both directions.
        let mut wired_to_8 = wiring[&8].clone();
        wired_to_8.sort_unstable();
        assert_eq!(wired_to_8, [3, 6, 7]);
        assert_eq!(wiring.len(), 9);
    }

    #[test]
    fn distances_in_the_example() {
        //   4--9--2
        //   |  |  |
        //   1--6--5
        //   |  |  |
        //   3--8--7
        let from_4 = distances_from(&read_wiring(EXAMPLE), 4);
        assert_eq!(from_4[&4], 0);
        assert_eq!(from_4[&9], 1);
        assert_eq!(from_4[&6], 2);
        assert_eq!(from_4[&7], 4);
    }

    #[test]
    fn grid_positions_put_every_wire_one_step_long() {
        let wiring = read_wiring(EXAMPLE);
        let positions = grid_positions(&wiring);
        assert_eq!(positions[&6], (1, 1)); // the middle stays the middle, however the grid is turned
        for (light, wires) in &wiring {
            for other in wires {
                let ((row_a, col_a), (row_b, col_b)) = (positions[light], positions[other]);
                assert_eq!((row_a - row_b).abs() + (col_a - col_b).abs(), 1);
            }
        }
    }
}
