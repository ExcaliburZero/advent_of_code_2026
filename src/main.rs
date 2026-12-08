use advent_of_code_2026::{day::Day, day01::Day01, day02::Day02};
use clap::Parser;

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    day: u8,
    part: u8,
}

fn main() {
    let days = get_days();
    let cli = Cli::parse();

    let day = days.get((cli.day - 1) as usize).unwrap();
    let result = match cli.part {
        1 => day.solve_1(),
        2 => day.solve_2(),
        _ => panic!(),
    };

    println!("{}", result);
}

fn get_days() -> Vec<Box<dyn Day>> {
    vec![Box::new(Day01 {}), Box::new(Day02 {})]
}
