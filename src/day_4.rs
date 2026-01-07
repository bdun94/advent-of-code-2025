use itertools::Itertools;
use std::cmp::{max, min};

use crate::utils::file::read_and_get_lines_as_vector;

pub fn get_adjacent_cells(source: &[Vec<char>], i: usize, j: usize) -> Vec<char> {
    let max_row_value = source.len() - 1;
    let max_col_value = source.first().map(|row| row.len()).unwrap_or(0) - 1;

    let min_row = max(0, i.saturating_sub(1));
    let min_col = max(0, j.saturating_sub(1));

    let max_row = min(i + 1, max_row_value);
    let max_col = min(j + 1, max_col_value);

    let mut result: Vec<char> = Vec::new();

    for row in min_row..=max_row {
        for col in min_col..=max_col {
            if row == i && col == j {
                continue;
            }
            result.push(source[row][col]);
        }
    }
    result
}

pub fn check_cell(matrix: &[Vec<char>], i: usize, j: usize) -> bool {
    if matrix[i][j] == '.' {
        return false;
    }

    let cells_to_check = get_adjacent_cells(matrix, i, j);

    let char_counts = cells_to_check.iter().counts();

    match char_counts.get(&'@') {
        Some(&towel_count) => towel_count < 4,
        None => true,
    }
}

pub fn solution_part_one(file_name: &str) {
    let lines = read_and_get_lines_as_vector(file_name).unwrap();

    let matrix: Vec<Vec<char>> = lines.iter().map(|line| line.chars().collect()).collect();

    let max_cols = matrix.first().map(|row| row.len()).unwrap_or(0);

    let mut result = 0;

    for i in 0..matrix.len() {
        for j in 0..max_cols {
            if check_cell(&matrix, i, j) {
                result += 1;
            }
        }
    }
    println!("Solution is {}", result);
}
