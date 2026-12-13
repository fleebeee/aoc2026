use rayon::prelude::*;
use std::collections::VecDeque;

use advent_of_code::utils::{
    grid::Grid,
    point::{DOWN, LEFT, Point, RIGHT, UP},
};
use hashbrown::HashSet;
use pathfinding::directed::astar::astar;

advent_of_code::solution!(10);

fn parse_input(input: &str) -> Vec<Grid<u8>> {
    input.split("\n\n").map(|s| Grid::parse(s)).collect()
}

fn find_symbols(grid: &Grid<u8>, symbol: u8) -> Vec<Point> {
    grid.points().filter(|p| grid[*p] == symbol).collect()
}

fn bfs(grid: &Grid<u8>, start: Point, ends: &[Point]) -> Option<u64> {
    let mut visited = HashSet::new();
    let mut frontier = VecDeque::new();
    frontier.push_back((start, 0));

    while let Some((current, distance)) = frontier.pop_front() {
        if !visited.insert(current) {
            continue;
        }

        if ends.contains(&current) {
            return Some(distance);
        }

        for neighbor in grid.orthogonal_neighbors(current) {
            if grid[neighbor] == b'#' {
                continue;
            }

            frontier.push_back((neighbor, distance + 1));
        }
    }

    None
}

pub fn part_one(input: &str) -> Option<u64> {
    let grids = parse_input(input);

    let result = grids
        .iter()
        .map(|grid| {
            let starts = find_symbols(&grid, b'@');
            let ends = find_symbols(&grid, b'S');

            starts
                .iter()
                .filter_map(|start| bfs(&grid, *start, &ends))
                .sum::<u64>()
        })
        .product();

    Some(result)
}

fn solve_broadcast(
    grid: &Grid<u8>,
    starts: Vec<Point>,
    ends: &[Point],
    distances: &Grid<u64>,
) -> Option<u64> {
    let points = starts;

    fn successors(grid: &Grid<u8>, points: &[Point]) -> Vec<Vec<Point>> {
        let min = grid.points().next().unwrap();
        let max = grid.points().last().unwrap();

        [RIGHT, DOWN, LEFT, UP]
            .into_iter()
            .map(|dir| {
                points
                    .iter()
                    .map(|point| {
                        let next = (*point + dir).clamp(min, max);
                        if grid[next] == b'#' { *point } else { next }
                    })
                    .collect()
            })
            .collect()
    }

    fn heuristic(points: &[Point], distances: &Grid<u64>) -> u64 {
        points.iter().map(|p| distances[*p]).max().unwrap() as u64
    }

    fn success(points: &[Point], ends: &[Point]) -> bool {
        points.iter().all(|point| ends.contains(point))
    }

    astar(
        &points,
        |points| {
            successors(grid, points)
                .into_iter()
                .map(|next| (next, 1u64))
        },
        |points| heuristic(points, distances),
        |points| success(points, ends),
    )
    .map(|(_, cost)| cost)
}

// Just a BFS but in reverse
fn get_distance_grid(grid: &Grid<u8>, start: Point) -> Grid<u64> {
    let mut visited = HashSet::new();
    let mut frontier = VecDeque::new();
    frontier.push_back((start, 0));
    let mut distances = Grid::new(grid.width, grid.height, u64::MAX);

    while let Some((current, distance)) = frontier.pop_front() {
        if !visited.insert(current) {
            continue;
        }

        distances[current] = distance;

        for neighbor in grid.orthogonal_neighbors(current) {
            if grid[neighbor] == b'#' {
                continue;
            }

            frontier.push_back((neighbor, distance + 1));
        }
    }

    distances
}

pub fn part_two(input: &str) -> Option<u64> {
    let grids = parse_input(input);

    let result = grids
        .par_iter()
        .filter_map(|grid| {
            let starts = find_symbols(&grid, b'@');
            let ends = find_symbols(&grid, b'S');

            // This is a bit messy, but basically
            // we build a grid of distances to any exit
            // by combining some bfs results
            let distance_grids: Vec<_> = ends
                .iter()
                .map(|end| get_distance_grid(grid, *end))
                .collect();

            let mut distances = Grid::new(grid.width, grid.height, 0);

            for point in grid.points() {
                distances[point] = distance_grids
                    .iter()
                    .map(|distance_grid| distance_grid[point])
                    .min()
                    .unwrap();
            }

            solve_broadcast(&grid, starts, &ends, &distances)
        })
        .product();

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(11424));
    }
}
