use std::io::{Error, Result};

use crate::utils::file::{aggregate_lines, read_file_and_get_lines};

pub fn get_max_value_with_index(vec: &[u8], start: Option<usize>) -> (u8, usize) {
    let start = start.unwrap_or(0);
    let max_value = *vec.iter().max().unwrap();
    let position = vec.iter().position(|&i| i == max_value).unwrap();

    (max_value, start + position)
}

pub fn get_num_vector(line: &str) -> Vec<u8> {
    line.chars()
        .map(|c| c.to_digit(10))
        .map(|d| d.unwrap() as u8)
        .collect::<Vec<u8>>()
}

pub fn concactenate_number(num: &[u8]) -> u64 {
    num.iter().fold(0, |acc, &d| acc * 10 + (d as u64))
}

pub fn get_joltage_part_one(line: &str) -> u64 {
    let numbers = get_num_vector(line);

    // let (mut lead_digit_index, mut lead_digit) = get_max_value_with_index(&numbers, None);
    let (mut lead_digit, mut lead_digit_index) = get_max_value_with_index(&numbers, None);

    // If the max value is the last digit, find the second largest digit
    if lead_digit_index == numbers.len() - 1 {
        let (second_largest_value, second_largest_index) =
            get_max_value_with_index(&numbers[..numbers.len() - 1], None);

        lead_digit_index = second_largest_index;
        lead_digit = second_largest_value;
    }

    // find the largest digit positioned after the lead digit

    let start = lead_digit_index + 1;
    let (second_digit, _) = get_max_value_with_index(&numbers[start as usize..], Some(start));

    concactenate_number(&vec![lead_digit, second_digit])
}

pub fn get_next_digit(num: &[u8], voltage_position: u32, start: usize) -> (u8, usize) {
    assert!(voltage_position <= 11);

    let max_possible_length = 12 - voltage_position;

    let last_possible_index = num.len() - max_possible_length as usize;

    let search_range = &num[start + 1..=last_possible_index];

    get_max_value_with_index(search_range, Some(start + 1))
}

pub fn get_joltage_part_two(line: &str) -> u64 {
    let numbers = get_num_vector(line);

    let first_digit_range_end = numbers.len() - 12;

    let (mut lead_digit, mut start_index) =
        get_max_value_with_index(&numbers[..=first_digit_range_end], None);

    if start_index == first_digit_range_end {
        concactenate_number(&numbers[start_index..])
    } else {
        let mut result: Vec<u8> = vec![lead_digit];
        for i in 1..12 {
            let (next_digit, next_index) = get_next_digit(&numbers, i as u32, start_index);
            result.push(next_digit);
            start_index = next_index
        }
        concactenate_number(&result)
    }
}

pub fn solution_part_one(file_name: &str) {
    let solution =
        aggregate_lines(file_name, |acc, cur| acc + get_joltage_part_one(cur), 0).unwrap();

    println!("Solution is {}", solution);
}

pub fn solution_part_two(file_name: &str) {
    let solution =
        aggregate_lines(file_name, |acc, cur| acc + get_joltage_part_two(cur), 0).unwrap();

    println!("Solution is {}", solution);
}
