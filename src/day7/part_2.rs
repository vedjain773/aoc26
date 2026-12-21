use super::Inst;
use std::collections::{HashMap, HashSet};
use std::fs;

fn parse(str: &str) -> HashMap<&str, Vec<Inst>> {
    let mut result = HashMap::new();

    let lines: Vec<_> = str.lines().collect();
    for line in lines {
        let tokens: Vec<_> = line.split(' ').collect();

        let first = tokens[0];
        let third = tokens[2];

        if third.starts_with('+') || third.starts_with('-') {
            let offset: Vec<_> = third
                .split(',')
                .map(|x| x.parse::<i32>().unwrap())
                .collect();

            let from = tokens[4];

            let entry = result.entry(first).or_insert(Vec::new());
            entry.push(Inst::Offset(offset[0], offset[1], String::from(from)));
        } else if third.starts_with("at") {
            let fourth = tokens[3];

            let pos: Vec<_> = fourth
                .split(',')
                .map(|x| x.parse::<i32>().unwrap())
                .collect();

            let entry = result.entry(first).or_insert(Vec::new());
            entry.push(Inst::At(pos[0], pos[1]));
        } else if third.starts_with("between") {
            let fourth = tokens[3];
            let sixth = tokens[5];

            let entry = result.entry(first).or_insert(Vec::new());
            entry.push(Inst::Between(String::from(fourth), String::from(sixth)));
        }
    }

    result
}

const EPS: f64 = 1e-9;

fn gauss_jordan(coeff: &[Vec<i32>], aug: &[(i32, i32)]) -> Vec<Vec<f64>> {
    let num_rows = coeff.len();
    let num_cols = coeff[0].len();

    let mut m: Vec<Vec<f64>> = coeff
        .iter()
        .zip(aug.iter())
        .map(|(row, &(ax, ay))| {
            let mut r: Vec<f64> = row.iter().map(|&v| v as f64).collect();
            r.push(ax as f64);
            r.push(ay as f64);
            r
        })
        .collect();

    let mut pivot_row = 0;

    for col in 0..num_cols {
        if pivot_row == num_rows {
            break;
        }

        let best = (pivot_row..num_rows)
            .max_by(|&a, &b| m[a][col].abs().partial_cmp(&m[b][col].abs()).unwrap())
            .unwrap();

        if m[best][col].abs() < EPS {
            continue;
        }

        m.swap(pivot_row, best);

        let p = m[pivot_row][col];
        for v in m[pivot_row].iter_mut() {
            *v /= p;
        }

        let pivot = m[pivot_row].clone();
        for i in 0..num_rows {
            if i == pivot_row {
                continue;
            }
            let f = m[i][col];
            if f.abs() < EPS {
                continue;
            }
            for j in 0..m[i].len() {
                m[i][j] -= f * pivot[j];
            }
        }

        pivot_row += 1;
    }

    m
}

fn proc(data: &HashMap<&str, Vec<Inst>>) {
    let mut locations: HashSet<_> = data.keys().copied().collect();

    for (_, value) in data {
        for inst in value {
            match inst {
                Inst::Offset(_, _, loc) => {
                    locations.insert(loc.as_str());
                }
                Inst::Between(loc1, loc2) => {
                    locations.insert(loc1.as_str());
                    locations.insert(loc2.as_str());
                }
                Inst::At(_, _) => (),
            }
        }
    }

    let locations_vec: Vec<&str> = locations.iter().map(|x| *x).collect();
    let mut loc_pos_map = HashMap::new();

    for (i, location) in locations_vec.iter().enumerate() {
        loc_pos_map.insert(*location, i);
    }

    let num_locations = locations_vec.len();

    let mut matrix: Vec<_> = Vec::<Vec<i32>>::new();
    matrix.reserve(num_locations);

    let mut pos = Vec::new();
    pos.reserve(num_locations);

    for (loc, value) in data {
        let loc_pos = loc_pos_map[loc];

        for inst in value {
            let mut row = vec![0i32; num_locations];

            match inst {
                Inst::Offset(x, y, rel) => {
                    let rel_from = loc_pos_map[rel.as_str()];
                    row[loc_pos] = 1;
                    row[rel_from] = -1;

                    pos.push((*x, *y));
                }
                Inst::Between(rel_left, rel_right) => {
                    let rel_left_pos = loc_pos_map[rel_left.as_str()];
                    let rel_right_pos = loc_pos_map[rel_right.as_str()];

                    row[loc_pos] = 2;
                    row[rel_left_pos] = -1;
                    row[rel_right_pos] = -1;

                    pos.push((0i32, 0i32));
                }
                Inst::At(x, y) => {
                    row[loc_pos] = 1;
                    pos.push((*x, *y));
                }
            }

            matrix.push(row);
        }
    }

    let result_m = gauss_jordan(&matrix, &pos);
    let pos_x = loc_pos_map["X"];

    for row in result_m {
        if row[pos_x] != 0.0 {
            println!("{:?}", row);
        }
    }
}

pub fn soln() {
    const FILE_PATH: &str = "inputs/day7.txt";
    let content = fs::read_to_string(FILE_PATH).expect("Error while opening input file");

    let data = parse(content.as_str());
    let _result = proc(&data);
}
