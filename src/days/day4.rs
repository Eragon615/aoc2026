use crate::{
    ARGS,
    util::{get_input, get_input_vectored},
};

pub fn day4() {
    let mut answer = 0;
    if ARGS.part == 1 {
        let input = get_input_vectored();
        for line in input {
            answer += find_picture_size(line.chars().collect());
        }
    } else {
        let mut input = get_input();
        input.retain(|c| !c.is_whitespace());
        answer = find_picture_size(input.chars().collect());
    }
    println!("{answer}");
}

fn find_picture_size(barcode: Vec<char>) -> usize {
    let mut output = 0;
    'section: for i in 1..barcode.len() {
        // The picture is the array we want to compare to.
        let mut picture: Vec<char> = barcode[0..=i].to_vec();
        // The section is the chunk of the barcode we're inspecting
        for section in barcode.chunks(i).map(|c| c.to_vec()) {
            for j in 0..section.len() {
                if picture[j] == section[j] {
                    // Already matches, move on
                    continue;
                } else if picture[j] == '?' {
                    // match the picture's ? to the section
                    picture[j] = section[j];
                } else if section[j] == '?' {
                    continue;
                } else if picture[j] != section[j] {
                    // mismatch, try a different size
                    continue 'section;
                }
            }
            // That section matches
        }
        // All sections match
        output = i;
        break;
    }
    output
}
