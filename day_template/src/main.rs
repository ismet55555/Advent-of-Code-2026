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
use std::io::prelude::*;
use std::time::Instant; // tuple_windows, combinations, sorted, minmax, etc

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

/// Part 1 Calculations
fn part_1(input: String) -> i32 {
    println!("{}", input);
    11
}

//////////////////////////////////////////////////////////////////////////////

/// Part 2 Calculations
fn part_2(input: String) -> i32 {
    println!("{}", input);
    22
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

    let start_time = Instant::now();
    let part_1_input = load_text_file("inputs/sample_part1.txt");
    let part_1_output = part_1(part_1_input);
    println!(
        "Part 1: {} ({:.4} sec)\n\n",
        part_1_output,
        start_time.elapsed().as_secs_f64()
    );

    let start_time = Instant::now();
    let part_2_input = load_text_file("inputs/sample_part2.txt");
    let part_2_output = part_2(part_2_input);
    println!(
        "Part 2: {} ({:.4} sec)\n\n",
        part_2_output,
        start_time.elapsed().as_secs_f64()
    );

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
        let expected = 11;
        let actual = part_1(input);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_2() {
        let input = load_text_file("inputs/sample_part2.txt");
        let expected = 22;
        let actual = part_2(input);
        assert_eq!(expected, actual);
    }
}
