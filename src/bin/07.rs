use advent_of_code::utils::point::Point;
use hashbrown::HashMap;

advent_of_code::solution!(7);

#[derive(Debug)]
enum Location {
    Value(Point),
    Offset(Point, Box<Location>),
    Between(Box<Location>, Box<Location>),
    Placeholder(String),
}

fn parse_input(input: &str) -> HashMap<String, Location> {
    // Assign placeholders to any locations that would require
    // recursion because it would be a hassle and based on
    // the puzzle statement there are extranous entries anyway
    input
        .lines()
        .map(|line| {
            let (label, rest) = line.split_once(" is ").unwrap();
            let label = label.to_string();

            if rest.starts_with("at") {
                let (_, coords) = rest.split_once(' ').unwrap();
                let (x, y) = coords.split_once(',').unwrap();
                let point = Point::new(x.parse().unwrap(), y.parse().unwrap());

                (label, Location::Value(point))
            } else if rest.starts_with("between") {
                let (_, rest) = rest.split_once(' ').unwrap();
                let (a, b) = rest.split_once(" and ").unwrap();

                (
                    label,
                    Location::Between(
                        Box::new(Location::Placeholder(a.to_string())),
                        Box::new(Location::Placeholder(b.to_string())),
                    ),
                )
            } else {
                let (coords, a) = rest.split_once(" from ").unwrap();
                let (x, y) = coords.split_once(',').unwrap();
                let point = Point::new(x.parse().unwrap(), y.parse().unwrap());
                (
                    label,
                    Location::Offset(point, Box::new(Location::Placeholder(a.to_string()))),
                )
            }
        })
        .collect()
}

fn resolve(locations: &HashMap<String, Location>, location: &Location) -> Point {
    match location {
        Location::Value(point) => *point,
        Location::Placeholder(key) => resolve(locations, &locations[key]),
        Location::Offset(offset, location) => *offset + resolve(locations, location),
        Location::Between(a, b) => {
            let point_a = resolve(locations, a);
            let point_b = resolve(locations, b);

            Point::new((point_a.x + point_b.x) / 2, (point_a.y + point_b.y) / 2)
        }
    }
}

fn find_by_label(locations: &HashMap<String, Location>, label: String) -> Point {
    let location = &locations[&label];

    resolve(locations, location)
}

pub fn part_one(input: &str) -> Option<String> {
    let locations = parse_input(input);
    let point = find_by_label(&locations, "SHOVEL".to_string());
    let result = format!("{},{}", point.x, point.y);

    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    // Apparently a recursive approach isn't possible here
    // and we need to solve a system of linear equations
    let _values = parse_input(input);
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
