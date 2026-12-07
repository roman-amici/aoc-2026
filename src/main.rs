use clap::Parser;
use std::{path::PathBuf, process::exit};

mod day_1;
mod day_2;
mod day_3;
mod day_4;
mod day_5;
mod day_6;

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    day: u8,
    part: u8,

    #[arg(required = false)]
    input_file: Option<PathBuf>,
}

fn main() {
    let args = Args::parse();

    let input_file = if let Some(input_file) = args.input_file {
        input_file
    } else {
        PathBuf::from(format!("test-files/Day{}.txt", args.day))
    };

    println!("Running on input file: {:?}", input_file.to_str());
    println!("Trying Day{} Part {}", args.day, args.part);

    match args.day {
        1 => day_1::run(input_file, args.part),
        2 => day_2::run(input_file, args.part),
        3 => day_3::run(input_file, args.part),
        4 => day_4::run(input_file, args.part),
        5 => day_5::run(input_file, args.part),
        6 => day_6::run(input_file, args.part),
        _ => {
            println!("Day {} not implemented", args.day);
            exit(1);
        }
    };
}
