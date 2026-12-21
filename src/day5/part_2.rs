use super::*;

pub fn soln() {
    const FILE_PATH: &str = "src/day5/input.txt";
    let content = fs::read_to_string(FILE_PATH).expect("Error while opening input file");

    let commands = parse_cmds(&content);

    let mut hs: HashSet<usize> = HashSet::new();
    perstr_rec(&mut hs, &commands, 0);

    let sum: usize = hs.iter().sum();

    println!("Sum: {sum}");
}
