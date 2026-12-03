advent_of_code::solution!(2);

// 'r' to 'r' costs 6, 'r' to 'o' costs 1, etc.
// If we're currently on some other character than 'r', rotate
// the whole array to get the right pattern
const COST_PATTERN: [u8; 6] = [6, 1, 2, 3, 4, 5];

// Used to access COST_PATTERN
fn ascii_to_index(b: &u8) -> usize {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

fn solve_program(input: &[u8]) -> Option<u64> {
    let mut prev = 0; // 'r'
    let mut total = 0;

    for b in input {
        let curr = ascii_to_index(b);

        total += COST_PATTERN[(6 + curr - prev) % 6] as u64;
        prev = curr;
    }

    Some(total)
}

pub fn part_one(input: &str) -> Option<u64> {
    solve_program(input.trim().as_bytes())
}

fn ascii_to_ordered_index(b: &u8) -> usize {
    // The longest distance from 'r' is to another 'r'
    // From there, we just go backwards through the pattern
    match b {
        b'r' => 0,
        b'o' => 5,
        b'y' => 4,
        b'g' => 3,
        b'b' => 2,
        b'v' => 1,
        _ => unreachable!(),
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    // Order the program like "rvbgyo" where characters can repeat
    // Augment each character in the program with its corresponding
    // order index according to ascii_to_ordered_index
    // e.g. [('r', 0), ('y', 4)]
    let mut rearranged_input: Vec<_> = input
        .trim()
        .as_bytes()
        .iter()
        .map(|b| (b, ascii_to_ordered_index(b)))
        .collect();

    // Sort it by the order index, remove it and run the program as in part 1
    rearranged_input.sort_unstable_by(|a, b| a.1.cmp(&b.1));
    let rearranged_input: Vec<u8> = rearranged_input.iter().map(|t| *t.0).collect();
    solve_program(&rearranged_input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35));
    }
}
