use std::fs;

use crate::ARGS;

pub fn get_input() -> Vec<String> {
    let dir = { if ARGS.sample { "sample" } else { "input" } };
    let path = format!("{}/day{}.txt", dir, ARGS.day);
    let lines = fs::read_to_string(&path)
        .expect(&format!("Failed reading {}", &path))
        .lines()
        .map(String::from)
        .collect();
    lines
}
