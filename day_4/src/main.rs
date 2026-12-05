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

/// Find the smallest repeating pattern in a string
/// Note: We can assume that the pattern starts at index 0
fn get_min_repeating_pattern(barcode: &str) -> String {
    // Try every chunk size, from smallest to largest
    // (includes size 1 and the full length)
    for chunk_size in 1..=barcode.len() {
        // Chunk the color pattern
        let chunks_vec: Vec<Vec<char>> = barcode
            .chars()
            .chunks(chunk_size)
            .into_iter()
            .map(|c| c.collect::<Vec<_>>())
            .collect();

        // First chunk = possible pattern
        let pattern: &Vec<char> = &chunks_vec[0];

        // Compare every chunk to the pattern
        let mut is_repeating = true;
        for chunk in &chunks_vec {
            // The last chunk can be shorter - it must match the START of the pattern
            if chunk[..] != pattern[..chunk.len()] {
                is_repeating = false;
                break;
            }
        }

        // First match is the shortest, since we go smallest to largest
        if is_repeating {
            return pattern.iter().collect::<String>();
        }
    }

    String::new()
}

/// Get all ordered combinations of colors for a number of positions.
fn get_color_combination(colors: &str, positions: usize) -> Vec<Vec<char>> {
    std::iter::repeat_n(colors.chars(), positions)
        .multi_cartesian_product()
        .collect()
}

/// Tests out all color combinations for the open positions
/// and returns the shortest repeating pattern found
fn run_color_combinations(barcode: String, color_combinations: Vec<Vec<char>>) -> String {
    let barcode: Vec<char> = barcode.chars().collect();

    // Shortest pattern found so far (empty = nothing found yet)
    let mut shortest_pattern: String = String::new();

    for color_combination in color_combinations {
        let mut barcode_new: Vec<char> = Vec::new();
        let mut color_combination_iter = color_combination.iter();

        // Fill in each '?' with the next color from the combination
        for (ib, color) in barcode.clone().iter_mut().enumerate() {
            if *color == '?' {
                *color = *color_combination_iter.next().unwrap();
            }
            barcode_new.push(*color);
        }

        let pattern = get_min_repeating_pattern(&barcode_new.iter().collect::<String>());

        // Keep it if it's the first one, or shorter than what we have
        if shortest_pattern.is_empty() || pattern.len() < shortest_pattern.len() {
            shortest_pattern = pattern;
        }
    }

    shortest_pattern
}

/// Part 1 Calculations
fn part_1(input: String) -> i32 {
    let colors: String = String::from("roygbv");
    let barcodes: Vec<String> = input.lines().map(|l| l.to_string()).collect();

    let mut instruction_total: usize = 0;

    for barcode in barcodes {
        // Check all '?' or a single '?' --> 1 instruction
        let missing_count = barcode.chars().filter(|c| *c == '?').count();
        if missing_count == barcode.len() - 1 || missing_count == barcode.len() {
            instruction_total += 1;
            continue;
        }

        // No '?' within the barcode --> find repeating pattern
        if missing_count == 0 {
            let repeating_pattern = get_min_repeating_pattern(&barcode);
            instruction_total += repeating_pattern.len();
            continue;
        }

        // Apply combinations for the number of missing colors
        let color_combinations = get_color_combination(&colors, missing_count);
        let repeating_pattern = run_color_combinations(barcode, color_combinations);
        instruction_total += repeating_pattern.len();
    }

    instruction_total as i32
}

//////////////////////////////////////////////////////////////////////////////

/// Part 2 Calculations
fn part_2(input: String) -> i32 {
    println!("{}", input);

    let colors: String = String::from("roygbv");
    let barcode: String = input.replace("\n", "");

    dbg!(&barcode);

    // let mut instruction_total: usize = 0;

    let missing_count = barcode.chars().filter(|c| *c == '?').count();
    dbg!(missing_count);

    ///////////////////////////////////////////////////////////////////////
    // BUG: This will not work! Tried to allocate petabytes of memory
    // when trying to load up all the combinations. Need some other way ...
    ///////////////////////////////////////////////////////////////////////

    let color_combinations = get_color_combination(&colors, missing_count);
    dbg!(color_combinations.len());

    let repeating_pattern = run_color_combinations(barcode, color_combinations);
    dbg!(&repeating_pattern);

    let instruction_total = repeating_pattern.len();
    println!(
        "Repeating pattern: {} - +{}",
        repeating_pattern,
        repeating_pattern.len()
    );

    instruction_total as i32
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
    let part_1_input = load_text_file("inputs/input_part1.txt");
    let part_1_output = part_1(part_1_input);
    println!(
        "Part 1: {} ({:.4} sec)\n\n",
        part_1_output,
        start_time.elapsed().as_secs_f64()
    );

    // let start_time = Instant::now();
    // let part_2_input = load_text_file("inputs/sample_part2.txt");
    // let part_2_output = part_2(part_2_input);
    // println!(
    //     "Part 2: {} ({:.4} sec)\n\n",
    //     part_2_output,
    //     start_time.elapsed().as_secs_f64()
    // );
    println!("\nPart 2: SKIPPED :-(\n");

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
        let expected = 16;
        let actual = part_1(input);
        assert_eq!(expected, actual);
    }

    // #[test]
    // fn test_part_2() {
    //     let input = load_text_file("inputs/sample_part2.txt");
    //     let expected = 16;
    //     let actual = part_2(input);
    //     assert_eq!(expected, actual);
    // }
}
