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

fn find_distance_from_program(instructions: String) -> i32 {
    let waypoints: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut waypoints_cycle_iter = waypoints.iter().cycle();
    let _ = waypoints_cycle_iter.next().unwrap(); // skip 'r'

    let program_instructions = instructions.trim_end_matches('\n').chars();

    if instructions.contains('.') {
        error!("Instructions contain '.' character");
        return 0;
    };

    let mut robot_steps: u32 = 0;

    for instruction in program_instructions {
        let mut waypoint = *waypoints_cycle_iter.next().unwrap();
        robot_steps += 1;

        while waypoint != instruction {
            waypoint = *waypoints_cycle_iter.next().unwrap();
            robot_steps += 1;
        }
    }

    robot_steps as i32
}

fn find_distance_between_colors(waypoints: Vec<char>, color_1: char, color_2: char) -> i32 {
    let mut waypoints_cycle_iter = waypoints.iter().cycle();
    let mut waypoint = *waypoints_cycle_iter.next().unwrap();

    if color_1 == '.' || color_2 == '.' {
        error!("Colors contain '.' character");
        return 0;
    };

    let mut distance: i32 = 0;

    // find starting point - color 1
    while waypoint != color_1 {
        waypoint = *waypoints_cycle_iter.next().unwrap();
    }

    // find position of in relation color 2
    while waypoint != color_2 {
        waypoint = *waypoints_cycle_iter.next().unwrap();
        distance += 1;
    }

    distance
}

//////////////////////////////////////////////////////////////////////////////

/// Part 1 Calculations
fn part_1(input: String) -> i32 {
    // println!("{}", input);

    find_distance_from_program(input)
}

//////////////////////////////////////////////////////////////////////////////

/// Part 2 Calculations
fn part_2(input: String) -> i32 {
    // println!("{}", input);

    let waypoints: Vec<char> = vec!['r', 'o', 'y', 'g', 'b', 'v'];

    let mut instructions_array: Vec<char> = input.trim_end_matches('\n').chars().collect();
    // println!("{:?}", instructions_array);

    let size: usize = instructions_array.len();
    let mut instructions_out: Vec<char> = vec!['.'; size];

    // Handle very first item - start with 'r' if we have one, otherwise the highest color
    let (mut start_index, mut start_rank): (usize, usize) = (0, 0);
    for (index, item) in instructions_array.iter().enumerate() {
        let rank: usize = waypoints.iter().position(|w| w == item).unwrap();
        if *item == 'r' {
            start_index = index;
            break;
        }
        if rank >= start_rank {
            start_rank = rank;
            start_index = index;
        }
    }
    instructions_out[0] = instructions_array[start_index];
    instructions_array.remove(start_index);

    for index in 0..size - 1 {
        // println!("\n----------  {index}  ------------------");

        let current: char = instructions_out[index];
        let mut max: i32 = 0;
        let mut max_index: usize = 0;
        let mut max_char: char = 'x';

        for (index2, item) in instructions_array.iter().enumerate() {
            let mut distance = find_distance_between_colors(waypoints.clone(), current, *item);
            if current == *item {
                distance = 6;
            }
            // println!("c: {:?}, i: {:?}, dis: {:?}", current, item, distance);

            if distance >= max {
                max = distance;
                max_index = index2;
                max_char = instructions_array[index2];
            }
        }
        // println!("{:?} - {:?}", max, max_char);
        instructions_array.remove(max_index);
        instructions_out[index + 1] = max_char;
    }

    // println!("{:?}", &instructions_out);

    find_distance_from_program(instructions_out.into_iter().collect())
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

    let part_2_input = load_text_file("inputs/input_part2.txt");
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
        let expected = 16;
        let actual = part_1(input);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_2() {
        let input = load_text_file("inputs/sample_part2.txt");
        let expected = 32;
        let actual = part_2(input);
        assert_eq!(expected, actual);
    }
}
