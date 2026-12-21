use super::*;

// Note: calculates double the amount of squares
fn proc(grid: &str) -> usize {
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

    num_squares / 2
}

pub fn soln() {
    const FILE_PATH: &str = "src/day3/input.txt";
    let grid = fs::read_to_string(FILE_PATH).expect("Error while opening input file");

    let result = proc(grid.as_str());
    println!("Result: {}", result);
}
