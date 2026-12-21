use super::*;

fn follow_chain(data: &[Vec<char>], pos: (usize, usize), dir: usize) -> (usize, usize) {
    let mut next = pos;

    match dir {
        0 => next.1 -= 1,
        1 => next.1 += 1,
        2 => next.0 -= 1,
        3 => next.0 += 1,
        _ => (),
    }

    if data[next.0][next.1] == '.' {
        return next;
    }

    let inv_dir = if dir % 2 == 0 { dir + 1 } else { dir - 1 };

    let next_neighs = get_ch_states(data[next.0][next.1]);

    let valid_next_neighs: Vec<_> = next_neighs
        .iter()
        .enumerate()
        .filter(|(i, state)| **state == State::Toward && *i != inv_dir)
        .map(|(i, _)| i)
        .collect();

    if valid_next_neighs.is_empty() {
        return next;
    }

    let next_dir = valid_next_neighs[0];
    return follow_chain(data, next, next_dir);
}

fn is_adj(pos_1: (usize, usize), pos_2: (usize, usize)) -> (bool, (i32, i32)) {
    let pos_1i = (pos_1.0 as i32, pos_1.1 as i32);
    let pos_2i = (pos_2.0 as i32, pos_2.1 as i32);

    let diff_i = pos_1i.0 - pos_2i.0;
    let diff_j = pos_1i.1 - pos_2i.1;

    let diff_i_abs = diff_i.abs();
    let diff_j_abs = diff_j.abs();

    let cond = diff_i_abs + diff_j_abs == 1;
    (cond, (diff_i, diff_j))
}

fn solve(data: &mut Vec<Vec<char>>) {
    let rows = data.len();
    let cols = data[0].len();

    let mut unknowns = HashMap::new();

    for i in 0..rows {
        for j in 0..cols {
            if data[i][j] == '.' {
                let states = valid_neighbours(data, i, j);
                unknowns.insert((i, j), states);
            }
        }
    }

    while !unknowns.is_empty() {
        let keys_vec: Vec<_> = unknowns.keys().copied().collect();

        for pos in keys_vec {
            let states = unknowns.get(&pos).unwrap();

            let connected: Vec<_> = states
                .iter()
                .enumerate()
                .filter(|(_, state)| **state == State::Toward)
                .map(|(i, _)| i)
                .collect();

            if connected.is_empty() {
                continue;
            }

            let dir = connected[0];
            let open_end = follow_chain(&data, pos, dir);

            let (res_cond, res_off) = is_adj(pos, open_end);
            if res_cond {
                match res_off.0 {
                    -1 => {
                        unknowns.entry(pos).and_modify(|e| e[3] = State::Wall);
                        unknowns.entry(open_end).and_modify(|e| e[2] = State::Wall);
                    }
                    1 => {
                        unknowns.entry(pos).and_modify(|e| e[2] = State::Wall);
                        unknowns.entry(open_end).and_modify(|e| e[3] = State::Wall);
                    }
                    _ => (),
                }

                match res_off.1 {
                    -1 => {
                        unknowns.entry(pos).and_modify(|e| e[1] = State::Wall);
                        unknowns.entry(open_end).and_modify(|e| e[0] = State::Wall);
                    }
                    1 => {
                        unknowns.entry(pos).and_modify(|e| e[0] = State::Wall);
                        unknowns.entry(open_end).and_modify(|e| e[1] = State::Wall);
                    }
                    _ => (),
                }
            }
        }

        for (pos, states) in &unknowns {
            let valid_trails = filter_trails(states);

            if valid_trails.len() == 1 {
                let new_ch = valid_trails[0];
                data[pos.0][pos.1] = new_ch;
            }
        }

        unknowns.iter_mut().for_each(|(pos, states)| {
            if data[pos.0][pos.1] == '.' {
                *states = valid_neighbours(data, pos.0, pos.1);
            }
        });

        unknowns.retain(|pos, _| data[pos.0][pos.1] == '.');
    }
}

pub fn soln() {
    const FILE_PATH: &str = "src/day9/input.txt";
    let content = fs::read_to_string(FILE_PATH).expect("Error while opening input file");

    let mut data = parse(content.as_str());
    proc(&mut data);
    solve(&mut data);

    let time = get_time(&data);
    println!("Time taken: {time}");
}
