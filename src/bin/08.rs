advent_of_code::solution!(8);

fn parse_input(input: &str) -> (String, usize, usize) {
    let mut lines = input.lines();
    let first = lines.next().unwrap();
    let (_, seed) = first.split_once(' ').unwrap();
    let second = lines.next().unwrap();
    let (_, start) = second.split_once(": ").unwrap();
    let third = lines.next().unwrap();
    let (_, length) = third.split_once(": ").unwrap();

    (
        seed.to_string(),
        start.parse().unwrap(),
        length.parse().unwrap(),
    )
}

pub fn part_one(input: &str) -> Option<String> {
    let (seed, start, length) = parse_input(input);
    let start = start - 1; // Convert to 0-based indexing

    let mut password = Vec::with_capacity(start + length);
    password.extend(seed.bytes());

    let mut n = 1;
    while password.len() < start + length {
        let extension: Vec<_> = password.iter().skip(n - 1).take(n).rev().copied().collect();
        password.extend(extension);
        n += 1;
    }

    let result: String =
        String::from_utf8(password.iter().skip(start).take(length).copied().collect()).unwrap();

    Some(result)
}

const L: usize = 100_000_000_000_000;

pub fn part_two(input: &str) -> Option<String> {
    let (seed, start, length) = parse_input(input);
    let start = L + start - 1;
    // The seed is 8 characters long
    // The password:
    // Step 1: 8 + 1
    // Step 2: 8 + 1 + 2
    // Step 3: 8 + 1 + 2 + 3
    // Step N: 8 + (N(N+1))/2
    //
    // Then we need to find how many steps we need to calculate to
    // reach length L = 100_000_000_000_000
    //
    // N^2 + N + 16 - 2L = 0
    // N = (-1 + sqrt(8L - 63)) / 2
    // which rounds up to N = 14_142_136
    //
    // Step 14_142_136 requires 14_142_136 members starting at index
    // 14_142_136 - 1
    //
    // And those members are placed in reverse order at index
    // Step 1: 8
    // Step 2: 9
    // Step 3: 11
    // Step N: 8 + (N(N-1))/2
    //
    // N: 99_999_998_250_188

    let magic = 14_142_136;

    let mut password = Vec::with_capacity(magic * 2 - 1);
    password.extend(seed.bytes());

    let mut n = 1;
    while password.len() < magic * 2 - 1 {
        let extension: Vec<_> = password.iter().skip(n - 1).take(n).rev().copied().collect();
        password.extend(extension);
        n += 1;
    }

    n = magic;
    let extension: Vec<_> = password.iter().skip(n - 1).take(n).rev().copied().collect();

    let offset = seed.len() + n * (n - 1) / 2;
    let result: String = String::from_utf8(
        extension
            .iter()
            .skip(start - offset)
            .take(length)
            .copied()
            .collect(),
    )
    .unwrap();

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }
}
