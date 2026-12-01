use std::process::exit;
use std::fs::File;
use std::io::prelude::*;
use clap::Parser;

mod solver_1;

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
    let mut inputs_file = File::open(args.file).expect("Failed to open inputs file");
    let mut inputs = String::new();
    inputs_file.read_to_string(&mut inputs).expect("Failed to read inputs file");

    match args.day {
        1 => {
            solver_1::solve(inputs, !args.part2);
        }
        _ => {
            eprintln!("No solution for day {} available", args.day);
            exit(1);
        }
    }
}
