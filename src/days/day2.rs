use crate::util::get_input;

pub fn day2part1() {
    let input = get_input();
    let mut rainbow = Rainbow::R;
    let mut answer = 0;
    for letter in input.trim().chars() {
        let destination = Rainbow::from_char(&letter);
        rainbow.next();
        answer += 1;
        while destination != rainbow {
            rainbow.next();
            answer += 1;
        }
    }
    println!("{answer}");
}

pub fn day2part2() {
    let input = get_input();
    let mut rainbow = Rainbow::R;
    let mut answer = 0;
    let mut rainbow_vec: Vec<Rainbow> = input
        .trim()
        .chars()
        .map(|c| Rainbow::from_char(&c))
        .collect();
    rainbow_vec.sort_by_key(|r| *r as u32);
    for destination in rainbow_vec {
        rainbow.next();
        answer += 1;
        while destination != rainbow {
            rainbow.next();
            answer += 1;
        }
    }
    println!("{answer}");
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
#[repr(u32)]
enum Rainbow {
    R = 0,
    O = 5,
    Y = 4,
    G = 3,
    B = 2,
    V = 1,
}

impl Rainbow {
    fn next(&mut self) {
        *self = match self {
            Rainbow::R => Rainbow::O,
            Rainbow::O => Rainbow::Y,
            Rainbow::Y => Rainbow::G,
            Rainbow::G => Rainbow::B,
            Rainbow::B => Rainbow::V,
            Rainbow::V => Rainbow::R,
        }
    }

    fn from_char(value: &char) -> Self {
        match value.to_ascii_lowercase() {
            'r' => Rainbow::R,
            'o' => Rainbow::O,
            'y' => Rainbow::Y,
            'g' => Rainbow::G,
            'b' => Rainbow::B,
            'v' => Rainbow::V,
            _ => panic!(),
        }
    }
}
