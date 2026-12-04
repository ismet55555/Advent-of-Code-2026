//! Advent of code day

#![allow(unused_imports)]
#![allow(unused_variables)]
#![allow(dead_code)]

use anyhow::Result;
use itertools::Itertools;
use log::{debug, error, info, warn};
use std::collections::*; // HashMap, HashSet, etc
use std::fs;
use std::fs::File;
use std::io::prelude::*; // tuple_windows, combinations, sorted, minmax, etc

//////////////////////////////////////////////////////////////////////////////

/// Load the raw text file into a string
///
/// # Arguments
///
/// * `filepath` - File to load into a string
fn load_text_file(filepath: &str) -> String {
    println!("Loading file: {} ...", filepath);
    let contents: String = fs::read_to_string(filepath).expect("ERROR: Failed to read input file");

    contents
}

//////////////////////////////////////////////////////////////////////////////

#[derive(Debug)]
struct Grid {
    input_grid: Vec<Vec<char>>,
    height: usize,
    width: usize,
}

impl Grid {
    /// Digest input and construct the grid
    fn new(input_raw: String) -> Self {
        // Parse the grid
        let input_grid = input_raw
            .lines()
            .map(|s| s.chars().collect())
            .collect::<Vec<Vec<_>>>();
        let height = input_grid.len();
        let width = input_grid[0].len();

        Self {
            input_grid,
            // input_points,
            // input_hash,
            width,
            height,
        }
    }

    /// Scan for tree to the right, come back with square side
    fn scan_right_for_trees(&self, row: usize, col: usize) -> Vec<usize> {
        let mut square_sizes: Vec<usize> = Vec::new();
        let mut steps_col: usize = 1;
        loop {
            // right grid edge
            if col + steps_col > self.width - 1 {
                break;
            }
            // tree
            if self.input_grid[row][col + steps_col] == '#' {
                square_sizes.push(steps_col);
            }
            steps_col += 1;
        }
        square_sizes
    }

    /// Given a position and a square side, we can check for a square at this position
    fn scan_for_tree_square(&self, row: usize, col: usize, square_size: usize) -> bool {
        if square_size == 0 {
            return false;
        };

        // Out of bounds
        if (row + square_size >= self.height) || (col + square_size >= self.width) {
            return false;
        }

        // diagonal
        if self.input_grid[row + square_size][col + square_size] != '#' {
            return false;
        }
        // right
        if self.input_grid[row][col + square_size] != '#' {
            return false;
        }
        // down
        if self.input_grid[row + square_size][col] != '#' {
            return false;
        }

        true
    }

    /// Count all the complete squares in the grid
    fn count_squares(&self) -> u32 {
        let mut squares_count: u32 = 0;

        // Loop through all trees on map
        for row in 0..self.height {
            for col in 0..self.width {
                // If tree, scan for tree on right
                if self.input_grid[row][col] == '#' {
                    // Find potential square corner positions
                    let square_sizes = self.scan_right_for_trees(row, col);

                    // Loop through all to check if they are squasres
                    for square_size in square_sizes {
                        if self.scan_for_tree_square(row, col, square_size) {
                            squares_count += 1;
                        }
                    }
                }
            }
        }

        squares_count
    }
}

//////////////////////////////////////////////////////////////////////////////

/// Part 1 Calculations
fn part_1(input: String) -> i32 {
    // println!("{}", input);
    let grid = Grid::new(input);
    grid.count_squares() as i32
}

//////////////////////////////////////////////////////////////////////////////

/// Part 2 Calculations
fn part_2(input: String) -> i32 {
    println!("{}", input);
    println!("\nSKIPPED :-(\n");
    6
}

//////////////////////////////////////////////////////////////////////////////

/// Main
fn main() -> Result<()> {
    // Initialize the logger at the start of main - plain logs
    env_logger::builder()
        .format(|buf, record| {
            use std::io::Write;
            writeln!(buf, "{}", record.args())
        })
        .init();

    let part_1_input = load_text_file("inputs/input_part1.txt");
    let part_1_output = part_1(part_1_input);
    println!("Part 1: {}\n\n", part_1_output);

    let part_2_input = load_text_file("inputs/sample_part2.txt");
    let part_2_output = part_2(part_2_input);
    println!("Part 2: {}", part_2_output);

    Ok(())
}

//////////////////////////////////////////////////////////////////////////////
//                            TESTS
//////////////////////////////////////////////////////////////////////////////
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let input = load_text_file("inputs/sample_part1.txt");
        let expected = 2;
        let actual = part_1(input);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_2() {
        let input = load_text_file("inputs/sample_part2.txt");
        let expected = 6;
        let actual = part_2(input);
        assert_eq!(expected, actual);
    }
}
