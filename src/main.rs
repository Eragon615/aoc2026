mod args;
mod days;
mod util;

use args::*;
use clap::Parser;
use std::sync::LazyLock;

static ARGS: LazyLock<Args> = LazyLock::new(|| Args::parse());

fn main() {
    match (ARGS.day, ARGS.part) {
        (1, 1) => days::day1part1(),
        (1, 2) => days::day1part2(),
        _ => println!("Not yet..."),
    }
}
