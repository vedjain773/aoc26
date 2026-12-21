use std::fs;

pub mod part_2;

#[derive(Copy, Clone, PartialEq)]
enum Cond {
    None,
    Greater(i64),
    Less(i64),
}

enum Inst {
    Add(i64, Cond),
    Sub(i64, Cond),
}

fn parse(str: &str) -> Vec<Inst> {
    let lines: Vec<_> = str.lines().collect();

    let mut insts = Vec::new();
    for line in lines {
        let tokens: Vec<_> = line.split(' ').skip(2).collect();

        let cond = if tokens.len() == 7 {
            let num: i64 = tokens[6].parse().unwrap();

            if tokens.contains(&">") {
                Cond::Greater(num)
            } else {
                Cond::Less(num)
            }
        } else {
            Cond::None
        };

        let inst = if tokens[0].starts_with("acc") {
            let num: i64 = tokens[2].parse().unwrap();
            Inst::Add(num, cond)
        } else {
            let num: i64 = tokens[0].parse().unwrap();
            Inst::Sub(num, cond)
        };

        insts.push(inst);
    }

    insts
}

fn proc(insts: &[Inst], acc: &mut i64) {
    for inst in insts {
        match inst {
            Inst::Add(num, cond) => {
                let should_exe = match cond {
                    Cond::Greater(num) => *acc > *num,
                    Cond::Less(num) => *acc < *num,
                    Cond::None => true,
                };

                if !should_exe {
                    continue;
                }

                *acc += num;
            }
            Inst::Sub(num, cond) => {
                let should_exe = match cond {
                    Cond::Greater(num) => *acc > *num,
                    Cond::Less(num) => *acc < *num,
                    Cond::None => true,
                };

                if !should_exe {
                    continue;
                }

                *acc = *num - *acc;
            }
        }
    }
}

pub fn soln() {
    const FILE_PATH: &str = "src/day11/input.txt";
    let contents = fs::read_to_string(FILE_PATH).expect("Error while opening the file!");

    let inst_vec = parse(contents.as_str());
    let mut acc: i64 = 2026;

    proc(&inst_vec, &mut acc);
    println!("Total: {acc}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        const FILE_PATH: &str = "src/day11/test.txt";
        let contents = fs::read_to_string(FILE_PATH).expect("Error while opening the file!");

        let inst_vec = parse(contents.as_str());
        let mut acc: i64 = 2026;

        proc(&inst_vec, &mut acc);
        assert_eq!(acc, 3545);
    }
}
