use advent_of_code::utils::{
    grid::Grid,
    point::{DOWN, LEFT, Point, RIGHT, UP},
};

advent_of_code::solution!(9);

fn get_candidates(grid: &Grid<Vec<u8>>, point: Point) -> Vec<u8> {
    let right_incoming = point.x < grid.width - 1
        && grid[point + RIGHT]
            .iter()
            .all(|candidate| [b'-', b'7', b'J'].contains(candidate));

    let down_incoming = point.y < grid.height - 1
        && grid[point + DOWN]
            .iter()
            .all(|candidate| [b'|', b'L', b'J'].contains(candidate));

    let left_incoming = point.x > 0
        && grid[point + LEFT]
            .iter()
            .all(|candidate| [b'-', b'F', b'L'].contains(candidate));

    let up_incoming = point.y > 0
        && grid[point + UP]
            .iter()
            .all(|candidate| [b'|', b'F', b'7'].contains(candidate));

    let right_open = point.x < grid.width - 1
        && grid[point + RIGHT]
            .iter()
            .any(|candidate| [b'-', b'7', b'J'].contains(candidate));

    let down_open = point.y < grid.height - 1
        && grid[point + DOWN]
            .iter()
            .any(|candidate| [b'|', b'L', b'J'].contains(candidate));

    let left_open = point.x > 0
        && grid[point + LEFT]
            .iter()
            .any(|candidate| [b'-', b'L', b'F'].contains(candidate));

    let up_open = point.y > 0
        && grid[point + UP]
            .iter()
            .any(|candidate| [b'|', b'7', b'F'].contains(candidate));

    let mut candidates = vec![];

    if right_open && down_open && !left_incoming && !up_incoming {
        candidates.push(b'F');
    }

    if right_open && left_open && !down_incoming && !up_incoming {
        candidates.push(b'-');
    }

    if right_open && up_open && !down_incoming && !left_incoming {
        candidates.push(b'L');
    }

    if down_open && left_open && !right_incoming && !up_incoming {
        candidates.push(b'7');
    }

    if down_open && up_open && !right_incoming && !left_incoming {
        candidates.push(b'|');
    }

    if left_open && up_open && !right_incoming && !down_incoming {
        candidates.push(b'J');
    }

    candidates
}

fn reduce(mut grid: Grid<Vec<u8>>) -> Option<Grid<Vec<u8>>> {
    // First pass
    let mut todo = Vec::with_capacity((grid.width * grid.height) as usize);
    for y in 0..grid.height {
        for x in 0..grid.width {
            todo.push(Point::new(x, y));
        }
    }

    // Propagating changes
    while let Some(point) = todo.pop() {
        if grid[point].len() == 1 {
            continue;
        }

        let candidates = get_candidates(&grid, point);

        if candidates.is_empty() {
            return None;
        }

        if grid[point] != candidates {
            grid[point] = candidates;
            todo.extend(grid.orthogonal_neighbors(point));
        }
    }

    Some(grid)
}

fn count_time(grid: &Grid<Vec<u8>>) -> u64 {
    let mut time = 0;

    for y in 0..grid.height {
        for x in 0..grid.width {
            let point = Point::new(x, y);

            let multiplier = match grid[point][0] {
                b'|' => 2,
                b'-' => 3,
                b'F' => 5,
                b'7' => 7,
                b'L' => 11,
                b'J' => 13,
                _ => 0,
            };

            time += (1 + x * 1000 + y) * multiplier;
        }
    }

    time as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    let seed = Grid::parse(input);
    let mut grid = Grid::new(seed.width, seed.height, vec![]);

    // Setup
    for y in 0..grid.height {
        for x in 0..grid.width {
            let point = Point::new(x, y);
            grid[point] = match seed[point] {
                b'#' => vec![b'#'],
                b'7' => vec![b'7'],
                b'F' => vec![b'F'],
                b'J' => vec![b'J'],
                b'L' => vec![b'L'],
                b'-' => vec![b'-'],
                b'|' => vec![b'|'],
                b'.' => vec![b'7', b'F', b'J', b'L', b'-', b'|'],
                _ => unreachable!(),
            };
        }
    }

    grid = reduce(grid).unwrap();

    Some(count_time(&grid))
}

fn dfs(current: Grid<Vec<u8>>) -> Option<Grid<Vec<u8>>> {
    if current
        .values
        .iter()
        .any(|candidates| candidates.is_empty())
    {
        return None;
    }

    // TODO: We need to somehow select candidates that cause
    // the circuit to be a single giant loop
    let next = current
        .values
        .iter()
        .enumerate()
        .filter(|(_, candidates)| candidates.len() > 1)
        .min_by_key(|(_, candidates)| candidates.len());

    let Some((index, candidates)) = next else {
        return Some(current);
    };

    for &candidate in candidates {
        let mut branch = current.clone();
        branch.values[index] = vec![candidate];

        if let Some(solution) = reduce(branch).and_then(dfs) {
            return Some(solution);
        }
    }

    None
}

pub fn part_two(input: &str) -> Option<u64> {
    let seed = Grid::parse(input);
    let mut grid = Grid::new(seed.width, seed.height, vec![]);

    // Setup
    for y in 0..grid.height {
        for x in 0..grid.width {
            let point = Point::new(x, y);
            grid[point] = match seed[point] {
                b'#' => vec![b'#'],
                b'7' => vec![b'7'],
                b'F' => vec![b'F'],
                b'J' => vec![b'J'],
                b'L' => vec![b'L'],
                b'-' => vec![b'-'],
                b'|' => vec![b'|'],
                b'.' => vec![b'7', b'F', b'J', b'L', b'-', b'|'],
                _ => unreachable!(),
            };
        }
    }

    grid = reduce(grid).unwrap();

    let grid = dfs(grid).unwrap();

    //     for y in 0..grid.height {
    //         for x in 0..grid.width {
    //             let point = Point::new(x, y);
    //
    //             if grid[point].len() == 1 {
    //                 print!("{}", grid[point][0] as char);
    //             } else {
    //                 print!("{}", grid[point].len());
    //             }
    //         }
    //         println!();
    //     }
    //     println!();

    Some(count_time(&grid))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(290521));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
