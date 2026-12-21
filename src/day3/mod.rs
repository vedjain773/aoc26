use std::collections::HashSet;
use std::fs;

pub mod part_2;

fn proc(grid: &str) -> usize {
    let lines: Vec<_> = grid.lines().collect();

    let num_chars = lines[0].len();
    let num_lines = lines.len();

    let mut num_squares = 0;

    for i in 0..num_lines {
        let curr_chars: Vec<_> = lines[i].chars().collect();

        for start in 0..num_chars {
            for end in start..num_chars {
                if start == end {
                    continue;
                }

                if curr_chars[start] != '#' || curr_chars[end] != '#' {
                    continue;
                }

                let diff = end - start;
                let next_line_idx = i + diff;

                if next_line_idx >= num_lines {
                    continue;
                }

                let next_chars: Vec<_> = lines[next_line_idx].chars().collect();

                if next_chars[start] != '#' || next_chars[end] != '#' {
                    continue;
                }

                num_squares += 1;
            }
        }
    }

    num_squares
}

pub fn soln() {
    const FILE_PATH: &str = "src/day3/input.txt";
    let grid = fs::read_to_string(FILE_PATH).expect("Error while opening input file");

    let result = proc(grid.as_str());
    println!("Result: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        const FILE_PATH: &str = "src/day3/test.txt";
        let grid = fs::read_to_string(FILE_PATH).expect("Error while opening input file");

        let result = proc(grid.as_str());
        assert_eq!(result, 5);
    }
}
