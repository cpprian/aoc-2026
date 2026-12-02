use std::fmt::Display;
use std::time::Instant;

mod day1;
mod day2;

const PART1: &str = "part1";
const PART2: &str = "part2";

fn run<T: Display>(name: &str, f: impl Fn(&str) -> T, input: &str) {
    let start = Instant::now();
    let answer = f(input);

    println!("{name}: {answer} took: {:?}", start.elapsed());
}

fn main() {
    let day: u32 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .expect("usage: cargo run --release -- <number of day>");

    let input =
        std::fs::read_to_string(format!("inputs/day{day}.txt")).expect("file does not exist");

    match day {
        1 => {
            run(PART1, day1::part1, &input);
            run(PART2, day1::part2, &input);
        },
        2 => {
            run(PART1, day2::part2, &input);
            // run(PART2, day2::part2, &input);
        },
        _ => {
            todo!();
        }
    }
}
