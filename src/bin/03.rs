use advent_of_code::utils::{grid::Grid, point::Point};
use rayon::prelude::*;

advent_of_code::solution!(3);

fn get_corners(source: Point, size: i64) -> [Point; 3] {
    [
        // source is already handled in the main loop
        Point::new(source.x + size, source.y),
        Point::new(source.x, source.y + size),
        Point::new(source.x + size, source.y + size),
    ]
}

fn is_valid_square(grid: &Grid<u8>, source: Point, size: i64) -> bool {
    get_corners(source, size).iter().all(|p| grid[*p] == b'#')
}

fn count_grid_aligned_squares_from_point(grid: &Grid<u8>, source: Point) -> u64 {
    let mut count = 0;
    let max_size = (grid.width - source.x - 1).min(grid.height - source.y - 1);

    for size in 1..=max_size {
        if is_valid_square(grid, source, size) {
            count += 1;
        }
    }

    count
}

pub fn part_one(input: &str) -> Option<u64> {
    let grid = Grid::parse(input);
    let mut count = 0;

    for y in 0..grid.height {
        for x in 0..grid.width {
            let point = Point::new(x, y);

            if grid[point] == b'.' {
                continue;
            } else {
                count += count_grid_aligned_squares_from_point(&grid, point);
            }
        }
    }

    Some(count)
}

fn count_squares_from_point(grid: &Grid<u8>, source: Point) -> u64 {
    let mut count = 0;

    // 'source' => 1
    // 'second' => 2
    // etc.
    //
    // .1...
    // ....2
    // .....
    // 4....
    // ...3.
    //
    // 'corners' holds 2, 3 and 4

    // Loop through candidates for corner 2
    for y in source.y..grid.height {
        for x in source.x + 1..grid.width {
            let mut prev = source;
            let mut current = Point::new(x, y);
            let mut corners = vec![current];

            // Derive corners 3 and 4 using the delta between 1 and 2
            // and rotating it
            for _ in 0..2 {
                let delta = current - prev;
                let next = current + delta.clockwise();

                corners.push(next);

                prev = current;
                current = next;
            }

            if corners
                .iter()
                .all(|p| grid.in_bounds(p) && grid[*p] == b'#')
            {
                count += 1;
            }
        }
    }

    count
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid = Grid::parse(input);
    let size = grid.width * grid.height;

    let count = (0..size)
        .into_par_iter()
        .map(|i| {
            let point = Point::new(i % grid.width, i / grid.width);

            if grid[point] == b'.' {
                0
            } else {
                count_squares_from_point(&grid, point)
            }
        })
        .sum();

    Some(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(196));
    }
}
