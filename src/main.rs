mod args;
mod days;
mod util;

use args::*;
use clap::Parser;
use std::sync::LazyLock;

static ARGS: LazyLock<Args> = LazyLock::new(|| Args::parse());

fn main() {
    match (ARGS.day, ARGS.part) {
        (1, _) => days::day1(),
        (2, 1) => days::day2part1(),
        (2, 2) => days::day2part2(),
        (3, _) => days::day3(),
        (4, _) => days::day4(),
        _ => println!("Not yet..."),
    }
}
