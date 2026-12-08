use std::collections::HashSet;
use std::fs;

pub fn soln() {
    const FILE_PATH: &str = "inputs/day3.txt";
    let grid = fs::read_to_string(FILE_PATH).expect("Error while opening input file");

    let lines: Vec<_> = grid.lines().collect();
    let num_chars = lines[0].len();
    let num_lines = lines.len() - 1;

    let mut num_squares = 0;

    for i in 0..num_lines {
        let curr_chars: Vec<_> = lines[i].chars().collect();

        for start in 0..num_chars {
            for end in start..num_chars {
                if start == end {
                    continue;
                }

                if curr_chars[start] != '#' {
                    continue;
                }

                if curr_chars[end] != '#' {
                    continue;
                }

                let diff = end - start;
                let next_line_idx = i + diff;

                if next_line_idx >= num_lines {
                    break;
                }

                let next_chars: Vec<_> = lines[next_line_idx].chars().collect();

                if next_chars[start] != '#' {
                    continue;
                }

                if next_chars[end] != '#' {
                    continue;
                }

                num_squares += 1;
            }
        }
    }

    println!("Number of squares: {num_squares}");
}

// Note: calculates double the amount of squares
pub fn soln_part_2() {
    const FILE_PATH: &str = "inputs/day3.txt";
    let grid = fs::read_to_string(FILE_PATH).expect("Error while opening input file");

    let lines: Vec<_> = grid.lines().collect();
    let num_lines = lines.len();

    let mut num_squares = 0;
    let mut tree_pos = Vec::new();
    let mut tree_pos_hash = HashSet::new();

    for i in 0..num_lines {
        let char_iter = lines[i].chars().enumerate();

        for (idx, char) in char_iter {
            if char == '#' {
                tree_pos.push((i as i32, idx as i32));
                tree_pos_hash.insert((i as i32, idx as i32));
            }
        }
    }

    let num_trees = tree_pos.len();

    for i in 0..num_trees {
        let (p1_x, p1_y) = tree_pos[i];

        for j in i..num_trees {
            let (p2_x, p2_y) = tree_pos[j];

            if p2_x < p1_x && p2_y < p1_y {
                continue;
            }

            if p2_x == p1_x && p2_y == p1_y {
                continue;
            }

            let diff = (p2_x - p1_x, p2_y - p1_y);
            let rot = (-diff.1, diff.0);

            let p3 = (p1_x + rot.0, p1_y + rot.1);
            let p4 = (p2_x + rot.0, p2_y + rot.1);

            if !tree_pos_hash.contains(&p3) || !tree_pos_hash.contains(&p4) {
                continue;
            }

            num_squares += 1;
        }
    }

    println!("Number of squares: {num_squares}");
}
