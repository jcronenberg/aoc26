use clap::Parser;
use std::process::exit;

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
    let inputs = std::fs::read_to_string(args.file).expect("Failed to read inputs file");

    match args.day {
        1 => {
            println!("Solution: {}", solver_1::solve(inputs, !args.part2));
        }
        _ => {
            eprintln!("No solution for day {} available", args.day);
            exit(1);
        }
    }
}
