use std::collections::HashMap;
use std::fs;

pub mod part_2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Toward,
    Wall,
    Unknown,
}

fn parse(str: &str) -> Vec<Vec<char>> {
    let lines: Vec<_> = str
        .lines()
        .map(|x| {
            let char_vec: Vec<_> = x.chars().collect();
            char_vec
        })
        .collect();

    lines
}

fn valid_neighbours(data: &[Vec<char>], i: usize, j: usize) -> Vec<State> {
    let rows = data.len();
    let cols = data[0].len();

    let left = j != 0;
    let right = j < cols - 1;
    let up = i != 0;
    let down = i < rows - 1;

    let mut states = vec![State::Wall; 4];

    if left {
        let ch = data[i][j - 1];
        states[0] = if ch == 'F' || ch == 'L' || ch == '-' {
            State::Toward
        } else if ch == '.' {
            State::Unknown
        } else {
            State::Wall
        }
    }

    if right {
        let ch = data[i][j + 1];
        states[1] = if ch == '7' || ch == 'J' || ch == '-' {
            State::Toward
        } else if ch == '.' {
            State::Unknown
        } else {
            State::Wall
        }
    }

    if up {
        let ch = data[i - 1][j];
        states[2] = if ch == 'F' || ch == '7' || ch == '|' {
            State::Toward
        } else if ch == '.' {
            State::Unknown
        } else {
            State::Wall
        }
    }

    if down {
        let ch = data[i + 1][j];
        states[3] = if ch == 'L' || ch == 'J' || ch == '|' {
            State::Toward
        } else if ch == '.' {
            State::Unknown
        } else {
            State::Wall
        }
    }

    states
}

fn get_ch_states(ch: char) -> Vec<State> {
    match ch {
        '-' => vec![State::Toward, State::Toward, State::Wall, State::Wall],
        '|' => vec![State::Wall, State::Wall, State::Toward, State::Toward],
        '7' => vec![State::Toward, State::Wall, State::Wall, State::Toward],
        'F' => vec![State::Wall, State::Toward, State::Wall, State::Toward],
        'J' => vec![State::Toward, State::Wall, State::Toward, State::Wall],
        _lo => vec![State::Wall, State::Toward, State::Toward, State::Wall],
    }
}

fn filter_trails(states: &[State]) -> Vec<char> {
    let possible_trails = vec!['-', '|', 'F', 'J', 'L', '7'];

    let valid_trails: Vec<_> = possible_trails
        .iter()
        .filter(|x| {
            let x_states = get_ch_states(**x);
            (0..4).all(|i| states[i] == State::Unknown || states[i] == x_states[i])
        })
        .map(|x| *x)
        .collect();

    valid_trails
}

fn proc(data: &mut Vec<Vec<char>>) {
    let rows = data.len();
    let cols = data[0].len();

    loop {
        let mut flag = false;

        for i in 0..rows {
            for j in 0..cols {
                let ch = data[i][j];
                if ch != '.' {
                    continue;
                }

                let states = valid_neighbours(data, i, j);
                let valid_trails = filter_trails(&states);

                if valid_trails.len() == 1 {
                    let new_ch = valid_trails[0];
                    data[i][j] = new_ch;
                    flag = true;
                }
            }
        }

        if !flag {
            break;
        }
    }
}

fn get_time(data: &[Vec<char>]) -> usize {
    let rows = data.len();
    let cols = data[0].len();

    let mut ch_pf = HashMap::new();

    ch_pf.insert('|', 2);
    ch_pf.insert('-', 3);
    ch_pf.insert('F', 5);
    ch_pf.insert('7', 7);
    ch_pf.insert('L', 11);
    ch_pf.insert('J', 13);

    let mut total_time = 0;

    for i in 0..rows {
        for j in 0..cols {
            let ch = data[i][j];
            if !ch_pf.contains_key(&ch) {
                continue;
            }

            let pf = 1 + i + j * 1000;
            total_time += ch_pf[&ch] * pf;
        }
    }

    total_time
}

fn render(grid: &[Vec<char>]) -> String {
    grid.iter()
        .map(|row| row.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn soln() {
    const FILE_PATH: &str = "src/day9/input.txt";
    let content = fs::read_to_string(FILE_PATH).expect("Error while opening input file");

    let mut data = parse(content.as_str());
    proc(&mut data);
    let time = get_time(&data);

    println!("Time taken: {time}");
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_1() {
        const FILE_PATH: &str = "src/day9/test.txt";
        let content = fs::read_to_string(FILE_PATH).expect("Error while opening input file");

        let mut data = parse(content.as_str());
        proc(&mut data);
        let time = get_time(&data);

        assert_eq!(time, 1853455);
    }
}
