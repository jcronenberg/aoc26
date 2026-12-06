use clap::Parser;
use std::{collections::HashMap, process::exit};

mod solver_1;
mod solver_2;
mod solver_3;
mod solver_4;
mod solver_5;
mod solver_6;

// Tests aren't shipped with the repo.
#[cfg(test)]
mod tests;

/// Solve Advent of Code puzzles
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Day solver
    day: u8,

    /// Run part2 of the day
    #[clap(short, long)]
    part2: bool,

    /// Inputs file
    file: String,
}

fn main() {
    let args = Args::parse();
    let inputs = std::fs::read_to_string(args.file).expect("Failed to read inputs file");

    match args.day {
        1 => {
            println!("Solution: {}", solver_1::solve(inputs, !args.part2));
        }
        2 => {
            if !args.part2 {
                println!("Solution: {}", solver_2::solve(inputs));
            } else {
                println!("Solution: {}", solver_2::solve_max(inputs));
            }
        }
        3 => {
            println!("Solution: {}", solver_3::solve(inputs, args.part2));
        }
        4 => {
            println!("Solution: {}", solver_4::solve(inputs, args.part2));
        }
        5 => {
            println!("Solution: {}", solver_5::solve(inputs, args.part2));
        }
        6 => {
            if !args.part2 {
                println!("Solution: {}", solver_6::solve(inputs));
            } else {
                let coords: HashMap<u32, [i32; 2]> =
                    HashMap::from([(1, [47, 30]), (2, [29, 59]), (3, [56, 35])]);
                println!(
                    "Solution: {:?}",
                    solver_6::solve_part2(inputs, 2026, coords)
                );
            }
        }
        _ => {
            eprintln!("No solution for day {} available", args.day);
            exit(1);
        }
    }
}
