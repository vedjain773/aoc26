use std::collections::HashMap;
use std::fs;

pub mod part_2;

fn proc(program: &mut String) -> usize {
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

    result
}

pub fn soln() {
    const FILE_PATH: &str = "src/day2/input.txt";
    let mut program = fs::read_to_string(FILE_PATH).expect("Error while opening the input file");

    let result = proc(&mut program);
    println!("Result: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let mut program = String::from("obbvb");

        let result = proc(&mut program);
        assert_eq!(result, 16);
    }
}
