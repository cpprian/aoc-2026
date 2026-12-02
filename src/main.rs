use std::fmt::Display;
use std::time::Instant;

mod day1;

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

    run("part1", day1::part1, &input);
    run("part2", day1::part2, &input);
}
