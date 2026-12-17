//[0->4] [/2] [oct] [8] [*7] [1->9] [*6] [bksp] [9]
use std::collections::HashSet;
use std::fs;

#[derive(Clone)]
enum Command {
    Append(usize),
    Multiply(usize),
    RndDown(usize),
    Replace(usize, usize),
    Octal,
    Bksp,
}

fn parse_cmds(str: &str) -> Vec<Command> {
    let mut commands = Vec::new();

    let terms: Vec<&str> = str
        .split_whitespace()
        .map(|t| t.trim_start_matches('[').trim_end_matches(']'))
        .collect();

    for term in terms {
        let chars: Vec<char> = term.chars().collect();
        let first = chars[0];

        if chars.len() == 1 {
            commands.push(Command::Append(first.to_digit(10).unwrap() as usize));
            continue;
        }

        let second = chars[1];

        match first {
            'b' => commands.push(Command::Bksp),
            'o' => commands.push(Command::Octal),
            '/' => commands.push(Command::RndDown(second.to_digit(10).unwrap() as usize)),
            '*' => commands.push(Command::Multiply(second.to_digit(10).unwrap() as usize)),
            _ => {
                let first_dig = first.to_digit(10).unwrap() as usize;
                let sec_dig = chars[3].to_digit(10).unwrap() as usize;

                commands.push(Command::Replace(first_dig, sec_dig));
            }
        }
    }

    commands
}

fn apply_cmd(num: &usize, cmd: &Command) -> usize {
    let res: usize = match cmd {
        Command::Append(no) => num * 10 + no,
        Command::Multiply(no) => num * no,
        Command::RndDown(no) => num / no,
        Command::Bksp => num / 10,
        Command::Replace(no_1, no_2) => {
            let num_str = format!("{}", &num);
            let to_replace = format!("{}", no_1);
            let replace_with = format!("{}", no_2);

            let res_str = num_str.replace(&to_replace, &replace_with);
            res_str.parse().unwrap()
        }
        Command::Octal => {
            let num_str = format!("{num:o}");
            usize::from_str_radix(num_str.as_str(), 10).unwrap()
        }
    };

    res
}

fn perstr(str: &str) -> usize {
    let commands = parse_cmds(str);
    let mut num_set = HashSet::new();

    for cmd_0 in &commands {
        let num_0 = apply_cmd(&0, cmd_0);
        num_set.insert(num_0);

        for cmd_1 in &commands {
            let num_1 = apply_cmd(&num_0, cmd_1);
            num_set.insert(num_1);

            for cmd_2 in &commands {
                let num_2 = apply_cmd(&num_1, cmd_2);
                num_set.insert(num_2);
            }
        }
    }

    let sum: usize = num_set.iter().sum();
    sum
}

fn perstr_rec(hash_set: &mut HashSet<usize>, commands: &Vec<Command>, num: usize) {
    for cmd in commands {
        let res = apply_cmd(&num, cmd);
        let quotient = res / 10000;

        if quotient < 1 {
            if hash_set.insert(res) {
                perstr_rec(hash_set, commands, res);
            }
        }
    }
}

pub fn soln() {
    const FILE_PATH: &str = "inputs/day5.txt";
    let content = fs::read_to_string(FILE_PATH).expect("Error while opening input file");

    let sum = perstr(&content);
    println!("Sum: {sum}");
}

pub fn soln_part_2() {
    const FILE_PATH: &str = "inputs/day5.txt";
    let content = fs::read_to_string(FILE_PATH).expect("Error while opening input file");

    let commands = parse_cmds(&content);

    let mut hs: HashSet<usize> = HashSet::new();
    perstr_rec(&mut hs, &commands, 0);

    let sum: usize = hs.iter().sum();

    println!("Sum: {sum}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let inp_str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let sum = perstr(inp_str);
        assert_eq!(sum, 4268);
    }
}
