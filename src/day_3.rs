use std::io::{BufRead, BufReader, Error, ErrorKind, Lines, Result};

use crate::utils::file::read_file_and_get_lines;

pub fn aggregate_lines<T, F>(file_name: &str, reducer: F, init: T) -> Result<T>
where
    F: Fn(T, &str) -> T,
{
    let lines = read_file_and_get_lines(file_name)?;

    let value = lines.into_iter().try_fold(init, |acc: T, cur| {
        let line = cur?;
        Ok::<T, Error>(reducer(acc, &line))
    })?;

    Ok(value)
}

pub fn get_joltage_part_one(line: &str) {
    let chars = line.chars().map(|c| c.to_digit(10));
}

pub fn solution_part_one(line: &str) {}
