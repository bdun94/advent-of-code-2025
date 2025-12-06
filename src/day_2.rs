use crate::utils::file::read_one_line;
use std::{collections::HashSet, str::from_utf8};

pub fn parse_line(line: &str) -> Vec<(u64, u64)> {
    let split_line = line.split(",");
    split_line
        .map(|range: &str| match range.split_once("-") {
            Some((start, end)) => (start.parse::<u64>().unwrap(), end.parse::<u64>().unwrap()),
            None => panic!("Incorrectly formatted string"),
        })
        .collect()
}

fn get_num_digits(n: u64) -> u64 {
    (n as f64).log10().floor() as u64 + 1
}

pub fn evaluate_number_part_one(number: u64) -> bool {
    if get_num_digits(number) % 2 != 0 {
        return false;
    }
    let num_string = number.to_string();
    let midpoint_byte = num_string.len() / 2;

    let num_as_str = num_string.as_str();
    let (a, b) = num_as_str.split_at(midpoint_byte);
    a == b
}

pub fn evalute_number_part_two(number: u64) -> bool {
    let num_string: String = number.to_string();

    let midpoint_byte = num_string.len() / 2;

    (1..=midpoint_byte)
        .filter(|&i| num_string.len() % i == 0)
        .any(|i| {
            let chunk_set: HashSet<&str> = num_string
                .as_bytes()
                .chunks(i)
                .map(|x| from_utf8(x).unwrap())
                .collect();

            chunk_set.len() == 1
        })
}

pub fn evaluate_range<F>(range: &(u64, u64), evaluator: F) -> HashSet<u64>
where
    F: Fn(u64) -> bool,
{
    let &(start, end) = range;
    (start..=end)
        .filter(|i| evaluator(*i))
        .collect::<HashSet<u64>>()
}

pub fn solution_part_one(file_name: &str) {
    if let Ok(line) = read_one_line(file_name) {
        let ranges = parse_line(&line);

        let result: HashSet<u64> = ranges
            .iter()
            .flat_map(|r| evaluate_range(r, evaluate_number_part_one).into_iter()) // into_iter is needed to transfer ownership
            .collect();
        let result_sum: u64 = result.iter().sum();
        println!("Result is: {}", result_sum)
    }
}

pub fn solution_part_two(file_name: &str) {
    if let Ok(line) = read_one_line(file_name) {
        let ranges = parse_line(&line);

        let result: HashSet<u64> = ranges
            .iter()
            .flat_map(|r| evaluate_range(r, evalute_number_part_two).into_iter()) // into_iter is needed to transfer ownership
            .collect();
        let result_sum: u64 = result.iter().sum();
        println!("Result is: {}", result_sum)
    }
}

#[cfg(test)]
mod tests {
    use crate::day_2::{evaluate_number_part_one, evalute_number_part_two};

    #[test]
    fn test_evaluate_number_part_1_true() {
        assert!(evaluate_number_part_one(123123));
        assert!(evaluate_number_part_one(11))
    }

    #[test]
    fn test_evaluate_number_part_1_false() {
        assert!(!evaluate_number_part_one(12312));
        assert!(!evaluate_number_part_one(1213));
        assert!(!evaluate_number_part_one(1221));
    }

    #[test]
    fn test_evaluate_number_part_2_true() {
        assert!(evalute_number_part_two(999));
        assert!(evalute_number_part_two(1010));
        assert!(evalute_number_part_two(1188511885));
        assert!(evalute_number_part_two(222222));
        assert!(evalute_number_part_two(38593859));
        assert!(evalute_number_part_two(824824824));
    }

    #[test]
    fn test_evaluate_number_part_2_false() {
        assert!(!evalute_number_part_two(1111112));
    }
}
