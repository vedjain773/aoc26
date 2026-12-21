use super::*;

fn proc(program: &mut String) -> usize {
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

    result
}

pub fn soln() {
    const FILE_PATH: &str = "src/day2/input.txt";
    let mut program = fs::read_to_string(FILE_PATH).expect("Error while opening the input file");

    let result = proc(&mut program);
    println!("Result: {}", result);
}
