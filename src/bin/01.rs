use advent_of_code::utils::parse::parse_unsigned;
use itertools::Itertools;

advent_of_code::solution!(1);

fn get_sorted_count_id_tuples(mut ids: Vec<u64>) -> Vec<(usize, u64)> {
    ids.sort_unstable();

    ids.into_iter()
        .dedup_with_count()
        .sorted_unstable_by(|a, b| b.0.cmp(&a.0))
        .collect::<Vec<(usize, u64)>>()
}

pub fn part_one(input: &str) -> Option<u64> {
    let ids = parse_unsigned(input);
    let tuples = get_sorted_count_id_tuples(ids);
    let result = tuples.iter().take(3).map(|tuple| tuple.1).product();

    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let ids = parse_unsigned(input);
    let tuples = get_sorted_count_id_tuples(ids);
    let result = tuples.iter().rev().take(3).map(|tuple| tuple.1).product();

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
