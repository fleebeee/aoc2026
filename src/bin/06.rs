use advent_of_code::utils::{grid::Grid, point::Point};
use hashbrown::HashMap;

advent_of_code::solution!(6);

fn parse_input(input: &str) -> HashMap<usize, Vec<usize>> {
    let mut lights = HashMap::new();
    for line in input.lines() {
        let (key, rest) = line.split_once('-').unwrap();
        let key = key.parse().unwrap();
        let connections: Vec<_> = rest.split(',').map(|x| x.parse().unwrap()).collect();

        // Make the hash map bidirectional
        for connection in connections {
            lights.entry(key).or_insert(vec![]).push(connection);
            lights.entry(connection).or_insert(vec![]).push(key);
        }
    }

    lights
}

fn find_next_in_line(
    lights: &HashMap<usize, Vec<usize>>,
    prev: Option<usize>,
    curr: usize,
    sides: &Vec<usize>,
) -> Option<(usize, Vec<usize>)> {
    // Special case for the first step when prev is None
    if prev.is_none() {
        return lights[&curr]
            .iter()
            .copied()
            .find(|neighbor| !sides.contains(neighbor))
            .map(|next| (next, sides.clone()));
    }

    let mut new_sides = vec![];
    let mut next = None;

    'outer: for neighbor_key in &lights[&curr] {
        // Check if this is the neighbor we came from
        if *neighbor_key == prev.unwrap() {
            continue;
        }

        let neighbor_connections = &lights[neighbor_key];

        // Check if this neighbor is on the side
        for neighbor_neighbor_key in neighbor_connections {
            if sides.contains(neighbor_neighbor_key) {
                new_sides.push(*neighbor_key);
                continue 'outer;
            }
        }

        // A remaining neighbor must be good
        next = Some(neighbor_key);
    }

    // We found the end
    if next.is_none() {
        return None;
    }

    Some((*next.unwrap(), new_sides))
}

fn walk_line(lights: &HashMap<usize, Vec<usize>>, curr: usize, sides: &Vec<usize>) -> Vec<usize> {
    let mut visited = vec![curr];
    let mut prev = None;
    let mut curr = curr;
    let mut sides = sides.clone();

    while let Some((next, new_sides)) = find_next_in_line(&lights, prev, curr, &sides) {
        prev = Some(curr);
        curr = next;
        visited.push(curr);
        sides = new_sides;
    }

    visited
}

pub fn part_one(input: &str) -> Option<u64> {
    // D - B — A
    //     |   |
    //     E - C

    // 1. Find any corner A.
    // 2. Denote neighbors as B and C. Pick B.
    // 3. Pick a neighbor of B that isn't a neighbor to (discarded) C.
    //    Call it D.
    //    E is the discarded neighbor.
    // 4. Repeat 3 until we hit another corner
    // 5. Backtrack to half distance and use the same idea working toward the center

    let lights = parse_input(input);

    let corner = lights
        .iter()
        .find(|(_, connections)| connections.len() == 2)
        .unwrap();

    // Arbitrarily select a side
    let sides = vec![corner.1[0]];
    let curr = *corner.0;

    let col = walk_line(&lights, curr, &sides);
    let i_mid = col.len() / 2;
    let curr = col[i_mid];
    let sides = vec![col[i_mid - 1], col[i_mid + 1]];

    let row = walk_line(&lights, curr, &sides);
    let result = row[i_mid];

    Some(result as u64)
}

pub fn part_two(input: &str) -> Option<String> {
    let lights = parse_input(input);

    let corner = lights
        .iter()
        .find(|(_, connections)| connections.len() == 2)
        .unwrap();

    let sides = vec![corner.1[0]];
    let curr = *corner.0;

    // First walk a "column" that we'll use as starting nodes for rows
    let col = walk_line(&lights, curr, &sides);
    let size = col.len();

    let mut data_1d = Vec::with_capacity(size.pow(2));

    for j in 0..size {
        let mut sides = vec![];
        if j > 0 {
            sides.push(col[j - 1])
        };
        if j < size - 1 {
            sides.push(col[j + 1])
        };
        let curr = col[j];
        let row = walk_line(&lights, curr, &sides);
        data_1d.extend(row);
    }

    let mut grid = Grid {
        width: size as i64,
        height: size as i64,
        values: data_1d,
    };

    // Rotate and flip the grid
    loop {
        let first = grid.find(&1).unwrap();
        let second = grid.find(&2).unwrap();

        let delta = second - first;
        let expected = Point::new(29 - 47, 59 - 30);

        if expected.x.abs() != delta.x.abs() {
            grid = grid.rotate_clockwise();
            continue;
        }

        if expected.x != delta.x {
            grid = grid.flip_horizontal();
            continue;
        }

        if expected.y != delta.y {
            grid = grid.flip_vertical();
            continue;
        }

        break;
    }

    // Align the grid
    let first = grid.find(&1).unwrap();
    let offset = Point::new(47, 30) - first;

    let result = grid.find(&2026).unwrap() + offset;
    let result = format!("{},{}", result.x, result.y);

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
