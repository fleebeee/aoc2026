advent_of_code::solution!(4);

fn parse_input(input: &str) -> Vec<Vec<u8>> {
    input.lines().map(|line| line.bytes().collect()).collect()
}

fn split_barcode(barcode: &[u8], l: usize) -> Vec<Vec<u8>> {
    let mut barcode = barcode.to_vec();
    // Pad the barcode with '?'s
    barcode.resize(barcode.len().next_multiple_of(l), b'?');

    barcode.chunks(l).map(|chunk| chunk.to_vec()).collect()
}

fn is_valid_column(column: &[u8]) -> bool {
    let mut used_color = None;

    for color in column {
        match color {
            b'?' => continue,
            x => {
                // If we've already seen a color, it must match
                if let Some(c) = used_color {
                    if c != x {
                        return false;
                    }
                } else {
                    used_color = Some(x);
                }
            }
        }
    }

    true
}

fn solve_barcode(barcode: &[u8]) -> Option<usize> {
    for l in 1.. {
        let chunks = split_barcode(barcode, l);
        // Transpose the chunks
        // columns[i] holds a vector of the `i`th element of each chunk
        let columns: Vec<Vec<u8>> = (0..l)
            .map(|i| chunks.iter().map(|chunk| chunk[i]).collect())
            .collect();

        // Each column can hold at most 1 color
        if columns.iter().all(|column| is_valid_column(column)) {
            return Some(l);
        }
    }

    None
}

pub fn part_one(input: &str) -> Option<u64> {
    let barcodes = parse_input(input);

    let result = barcodes
        .iter()
        .map(|barcode| solve_barcode(barcode).unwrap())
        .sum::<usize>();

    Some(result as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let barcodes = parse_input(input);
    let barcodes = vec![barcodes.concat()];

    let result = barcodes
        .iter()
        .map(|barcode| solve_barcode(barcode).unwrap())
        .sum::<usize>();

    Some(result as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }
}
