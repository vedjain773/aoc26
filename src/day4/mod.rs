use std::collections::HashSet;
use std::fs;

fn check_all(indices: &Vec<usize>, chars: &Vec<char>, len: usize) -> bool {
    let chars_len: usize = chars.len();

    for index in indices {
        if index + len >= chars_len {
            break;
        }

        let first_ch = chars.iter().skip(*index);
        let chars_stepped: Vec<_> = first_ch.step_by(len).collect();
        let mut chset = HashSet::new();

        for ch in chars_stepped {
            if *ch != '?' {
                chset.insert(ch);
            }
        }

        if chset.len() != 1 {
            return false;
        }
    }

    true
}

fn perstr(str: &str) -> usize {
    let mut ch_set = HashSet::new();
    let chars: Vec<char> = str.chars().collect();
    let chars_enums: Vec<_> = str.chars().enumerate().collect();
    let mut indices: Vec<usize> = Vec::new();

    for (i, ch) in chars_enums {
        if ch != '?' {
            ch_set.insert(ch);
            indices.push(i);
        }
    }

    let min_len = ch_set.len();

    if min_len <= 1 {
        1
    } else {
        let start = indices[0];

        let mut len = min_len;
        while start + len < chars.len() {
            let is_valid_for_all = check_all(&indices, &chars, len);

            if is_valid_for_all {
                break;
            } else {
                len += 1;
            }
        }

        len
    }
}

pub fn soln() {
    const FILE_PATH: &str = "inputs/day4.txt";
    let content = fs::read_to_string(FILE_PATH).expect("Error while opening input file");

    let lines = content.lines();
    let mut result = 0;

    lines.for_each(|line| result += perstr(line));

    println!("Result: {result}");
}

pub fn soln_part_2() {
    const FILE_PATH: &str = "inputs/day4.txt";
    let content = fs::read_to_string(FILE_PATH).expect("Error while opening input file");

    let lines: Vec<_> = content.lines().collect();
    let mut str = String::new();

    for line in lines {
        str.push_str(line);
    }

    let result = perstr(str.as_str());
    println!("Result: {result}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::iter::zip;

    const TEST_CASES: [&str; 6] = [
        "rgbrgbrgbr",
        "?rv",
        "o??v???y",
        "??bg?v??",
        "??b?????",
        "???",
    ];

    const EXPECTED: [usize; 6] = [3, 2, 5, 4, 1, 1];

    #[test]
    fn test_1() {
        let iter = zip(TEST_CASES, EXPECTED);

        for (tc, exp_res) in iter {
            let result = perstr(tc);
            assert_eq!(result, exp_res);
        }
    }

    #[test]
    fn test_2() {
        let result = perstr("r???b");
        assert_eq!(result, 3);
    }
}
