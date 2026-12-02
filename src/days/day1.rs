use crate::util::get_input;
use std::collections::HashMap;

pub fn day1part1() {
    let input = get_input();
    let mut map = HashMap::new();
    for num in input {
        let number: u32 = num
            .parse()
            .expect(&format!("A non-number {} slipped in", num));
        *map.entry(number).or_insert(0u32) += 1;
    }
    let mut sort_list: Vec<_> = map.iter().collect();
    sort_list.sort_by(|a, b| b.1.cmp(a.1));
    let answer = sort_list[0].0 * sort_list[1].0 * sort_list[2].0;
    println!("{answer}");
}

pub fn day1part2() {
    let input = get_input();
    let mut map = HashMap::new();
    for num in input {
        let number: u32 = num
            .parse()
            .expect(&format!("A non-number {} slipped in", num));
        *map.entry(number).or_insert(0u32) += 1;
    }
    let mut sort_list: Vec<_> = map.iter().collect();
    sort_list.sort_by(|a, b| a.1.cmp(b.1));
    let answer = sort_list[0].0 * sort_list[1].0 * sort_list[2].0;
    println!("{answer}");
}
