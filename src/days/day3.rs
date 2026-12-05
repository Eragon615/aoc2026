use crate::{ARGS, util::get_input_vectored};
use std::collections::HashSet;

pub fn day3() {
    let input = get_input_vectored();
    let mut x: isize = 0;
    let mut answer = 0;
    let mut points = HashSet::new();
    for y in 0..input.len() {
        for c in input[y].chars() {
            if c == '#' {
                points.insert((x, y as isize));
            }
            x += 1;
        }
        x = 0;
    }

    if ARGS.part == 1 {
        //part 1 here
        for (i, top_left) in points.iter().enumerate() {
            for point in points.iter().skip(i + 1) {
                if (top_left.0 - point.0) == (top_left.1 - point.1) {
                    if points.contains(&(top_left.0, point.1))
                        && points.contains(&(point.0, top_left.1))
                    {
                        answer += 1;
                    }
                }
            }
        }
    } else {
        //part 2 here
        let mut squares = HashSet::new();
        for (i, top_left) in points.iter().enumerate() {
            for point in points.iter().skip(i + 1) {
                let perp = (point.0 - top_left.0, point.1 - top_left.1);
                let third_corner = (point.0 - perp.1, point.1 + perp.0);
                let fourth_corner = (top_left.0 - perp.1, top_left.1 + perp.0);
                if points.contains(&third_corner) && points.contains(&fourth_corner) {
                    let mut sorted: [(isize, isize); 4] =
                        [top_left.clone(), point.clone(), third_corner, fourth_corner];
                    sorted.sort_unstable();
                    squares.insert(sorted);
                }
            }
        }
        answer = squares.len();
    }

    println!("{answer}");
}
