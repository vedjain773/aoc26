use std::collections::HashMap;
use std::fs;

pub mod part_2;

enum Inst {
    At(i32, i32),
    Offset(i32, i32, String),
    Between(String, String),
}

fn parse(str: &str) -> HashMap<&str, Inst> {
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

            result.insert(
                first,
                Inst::Offset(offset[0], offset[1], String::from(from)),
            );
        } else if third.starts_with("at") {
            let fourth = tokens[3];

            let pos: Vec<_> = fourth
                .split(',')
                .map(|x| x.parse::<i32>().unwrap())
                .collect();

            result.insert(first, Inst::At(pos[0], pos[1]));
        } else if third.starts_with("between") {
            let fourth = tokens[3];
            let sixth = tokens[5];

            result.insert(
                first,
                Inst::Between(String::from(fourth), String::from(sixth)),
            );
        }
    }

    result
}

fn proc(data: &HashMap<&str, Inst>, target: &str) -> (i32, i32) {
    let inst_type = data.get(target).unwrap();

    match inst_type {
        Inst::At(x, y) => return (*x, *y),
        Inst::Offset(x, y, from) => {
            let (from_x, from_y) = proc(data, from.as_str());
            return (x + from_x, y + from_y);
        }
        Inst::Between(left, right) => {
            let (left_x, left_y) = proc(data, left.as_str());
            let (right_x, right_y) = proc(data, right.as_str());

            let new_x = (left_x + right_x) / 2;
            let new_y = (left_y + right_y) / 2;

            return (new_x, new_y);
        }
    }
}

pub fn soln() {
    const FILE_PATH: &str = "inputs/day7.txt";
    let content = fs::read_to_string(FILE_PATH).expect("Error while opening input file");

    let data = parse(content.as_str());
    let result = proc(&data, "SHOVEL");

    println!("Result: {:?}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        const FILE_PATH: &str = "src/day7/test.txt";
        let content = fs::read_to_string(FILE_PATH).expect("Error while opening input file");

        let data = parse(content.as_str());
        let result = proc(&data, "SHOVEL");

        assert_eq!(result, (10185, 13797));
    }
}
