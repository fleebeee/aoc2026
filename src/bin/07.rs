use advent_of_code::utils::point::Point;
use hashbrown::HashMap;
use z3::{
    Solver,
    ast::{Int, Real},
};

advent_of_code::solution!(7);

#[derive(Debug)]
enum Location {
    Value(Point),
    Offset(Point, Box<Location>),
    Between(Box<Location>, Box<Location>),
    Placeholder(String),
}

fn parse_input(input: &str) -> Vec<(String, Location)> {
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
    // Technically this gets rid of rows where the key is the same, but it
    // hands out the right answer so it's whatever
    let locations: HashMap<String, Location> = parse_input(input).into_iter().collect();
    let point = find_by_label(&locations, "SHOVEL".to_string());
    let result = format!("{},{}", point.x, point.y);

    Some(result)
}

pub fn part_two(input: &str) -> Option<String> {
    // Apparently a recursive approach isn't possible here
    // and we need to solve a system of linear equations.
    // I did that last year already (day 10), so let's bust out z3
    let solver = Solver::new();
    let locations = parse_input(input);

    // It turns out that the "between" statements result in
    // fractional numbers, so we'll have to use Real
    let point = |label: &str| {
        (
            Real::new_const(format!("{label}_x")),
            Real::new_const(format!("{label}_y")),
        )
    };

    let real = |int: i64| Int::from_i64(int).to_real();

    // The parse function puts integers inside an annoying
    // enum so we'll unpack them with this helper
    let label_from_location = |location: &Location| match location {
        Location::Placeholder(p) => p.clone(),
        _ => unreachable!(),
    };

    // Translate our locations to a format the solver can understand
    for (key, location) in locations {
        let (x, y) = point(&key);

        match location {
            Location::Value(p) => {
                solver.assert(x.eq(real(p.x)));
                solver.assert(y.eq(real(p.y)));
            }
            Location::Offset(offset, location) => {
                let label = label_from_location(&location);
                let (x1, y1) = point(&label);
                solver.assert(x.eq(x1 + real(offset.x)));
                solver.assert(y.eq(y1 + real(offset.y)));
            }
            Location::Between(l1, l2) => {
                let label1 = label_from_location(&l1);
                let label2 = label_from_location(&l2);
                let (x1, y1) = point(&label1);
                let (x2, y2) = point(&label2);
                solver.assert((&x * real(2)).eq(x1 + x2));
                solver.assert((&y * real(2)).eq(y1 + y2));
            }
            Location::Placeholder(_) => (),
        }
    }

    // Let the computer do the magic
    solver.check();
    let (x, y) = point("X");
    let model = solver.get_model()?;
    let result_x = model.eval(&x, true)?.approx(0);
    let result_y = model.eval(&y, true)?.approx(0);
    let result = format!("{result_x},{result_y}");

    Some(result)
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
