use std::collections::HashMap;
use std::fs;

pub fn soln() {
    const FILE_PATH: &str = "inputs/day2.txt";
    let mut program = fs::read_to_string(FILE_PATH).expect("Error while opening the input file");

    program.retain(|c| c != '\n' && c != '\r');

    let mut char_to_ind = HashMap::new();
    let arr = ['r', 'o', 'y', 'g', 'b', 'v'];

    for (index, element) in arr.into_iter().enumerate() {
        char_to_ind.insert(element, index);
    }

    let mut result = 0;
    let mut curr_pos = 0;

    let chars = program.chars();

    for char in chars {
        match char_to_ind.get(&char) {
            Some(ch_ind) => {
                if curr_pos < *ch_ind {
                    result += *ch_ind - curr_pos;
                    curr_pos = *ch_ind;
                } else {
                    result += 6 + ch_ind - curr_pos;
                    curr_pos = *ch_ind;
                }
            }
            None => println!("Key does not exist"),
        }
    }

    println!("Result: {result}");
}

pub fn soln_part_2() {
    const FILE_PATH: &str = "inputs/day2.txt";
    let mut program = fs::read_to_string(FILE_PATH).expect("Error while opening the input file");

    program.retain(|c| c != '\n' && c != '\r');

    let mut char_to_ind = HashMap::new();
    let arr = ['r', 'o', 'y', 'g', 'b', 'v'];

    for (index, element) in arr.into_iter().enumerate() {
        char_to_ind.insert(element, index);
    }

    let chars = program.chars();
    let mut char_count = HashMap::new();

    for char in chars {
        let count = char_count.entry(char).or_insert(0);
        *count += 1;
    }

    let mut curr_index = 6;
    let mut at = 0;
    let mut result = 0;

    while curr_index != 0 {
        let i = curr_index % 6;
        let ch = arr[i];

        match char_count.get(&ch) {
            Some(count) => {
                if *count != 0 {
                    result += count * 6;

                    if at < i {
                        result -= 6 - (i - at);
                    } else {
                        result -= at - i;
                    }

                    at = i;
                }
            }
            None => println!("character not present in char_count"),
        }

        curr_index -= 1;
    }

    println!("Result: {result}");
}
