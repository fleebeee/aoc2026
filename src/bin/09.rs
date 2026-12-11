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

fn reduce(mut grid: Grid<Vec<u8>>, mut todo: Vec<Point>) -> Option<Grid<Vec<u8>>> {
    // Handle propagating changes
    while let Some(point) = todo.pop() {
        if grid[point].len() == 1 || grid[point][0] == b'#' {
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

            let multiplier = match grid[point].as_slice() {
                [b'|'] => 2,
                [b'-'] => 3,
                [b'F'] => 5,
                [b'7'] => 7,
                [b'L'] => 11,
                [b'J'] => 13,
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

    let mut todo = Vec::with_capacity((grid.width * grid.height) as usize);
    for y in 0..grid.height {
        for x in 0..grid.width {
            todo.push(Point::new(x, y));
        }
    }

    grid = reduce(grid, todo).unwrap();

    Some(count_time(&grid))
}

fn walk(grid: &Grid<Vec<u8>>, visited: &mut Vec<bool>, start: Point) -> Option<usize> {
    // Try to walk through a loop starting from some point
    let mut todo = (None, start, 0);

    'outer: loop {
        let (prev, curr, size) = todo;

        if curr == start && prev.is_some() {
            return Some(size);
        }

        let index = (curr.y * grid.width + curr.x) as usize;
        if visited[index] {
            return None;
        }
        visited[index] = true;

        let own = grid[curr][0];
        let accept_right = [b'-', b'F', b'L'].contains(&own);
        let accept_down = [b'|', b'F', b'7'].contains(&own);
        let accept_left = [b'-', b'J', b'7'].contains(&own);
        let accept_up = [b'|', b'J', b'L'].contains(&own);

        for neighbor in grid.orthogonal_neighbors(curr) {
            if let Some(prev) = prev
                && neighbor == prev
            {
                continue;
            }

            if grid[neighbor].len() > 1 || grid[neighbor][0] == b'#' {
                continue;
            }

            let other = grid[neighbor][0];

            let acceptable = match neighbor - curr {
                RIGHT if accept_right => Some([b'J', b'7', b'-']),
                DOWN if accept_down => Some([b'J', b'L', b'|']),
                LEFT if accept_left => Some([b'L', b'F', b'-']),
                UP if accept_up => Some([b'7', b'F', b'|']),
                _ => None,
            };

            if let Some(acceptable) = acceptable
                && acceptable.contains(&other)
            {
                todo = (Some(curr), neighbor, size + 1);
                continue 'outer;
            }
        }

        return None;
    }
}

fn find_loop(grid: &Grid<Vec<u8>>) -> Option<usize> {
    let mut visited = vec![false; grid.values.len()];

    for y in 0..grid.height {
        for x in 0..grid.width {
            let point = Point::new(x, y);

            let index = (y * grid.width + x) as usize;
            if visited[index] || grid[point].len() > 1 || grid[point][0] == b'#' {
                continue;
            }

            if let Some(size) = walk(&grid, &mut visited, point) {
                return Some(size);
            }
        }
    }

    None
}

fn dfs(current: Grid<Vec<u8>>, target_size: usize) -> Option<Grid<Vec<u8>>> {
    // Abort if there's a conflict
    if current
        .values
        .iter()
        .any(|candidates| candidates.is_empty())
    {
        return None;
    }

    // Find any loop in the grid. If one can be found and
    // it's too small, prune this branch
    if let Some(size) = find_loop(&current) {
        if size != target_size {
            return None;
        }
    }

    // Find next cell to mutate
    let next = current
        .values
        .iter()
        .enumerate()
        .filter(|(_, candidates)| candidates.len() > 1)
        .min_by_key(|(_, candidates)| candidates.len());

    let Some((index, candidates)) = next else {
        // There's nothing to mutate, so the grid is complete
        return Some(current);
    };

    // Branch into every variation of this cell
    for &candidate in candidates {
        let mut branch = current.clone();
        branch.values[index] = vec![candidate];
        let point = Point::new(index as i64 % branch.width, index as i64 / branch.width);
        let new_todo = branch.orthogonal_neighbors(point);

        if let Some(solution) = reduce(branch, new_todo).and_then(|b| dfs(b, target_size)) {
            return Some(solution);
        }
    }

    None
}

// Could be faster if we used bitmasks instead of vectors for everything
pub fn part_two(input: &str) -> Option<u64> {
    let seed = Grid::parse(input);
    let mut grid = Grid::new(seed.width, seed.height, vec![]);
    let target_size = seed.values.iter().filter(|&&c| c != b'#').count();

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

    // First pass
    let mut todo = Vec::with_capacity((grid.width * grid.height) as usize);
    for y in 0..grid.height {
        for x in 0..grid.width {
            todo.push(Point::new(x, y));
        }
    }

    grid = reduce(grid, todo).unwrap();

    let grid = dfs(grid, target_size).unwrap();

    Some(count_time(&grid))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(2663193));
    }
}
