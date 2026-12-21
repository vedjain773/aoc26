use super::*;

pub fn soln() {
    const FILE_PATH: &str = "src/day4/input.txt";
    let content = fs::read_to_string(FILE_PATH).expect("Error while opening input file");

    let lines: Vec<_> = content.lines().collect();
    let mut str = String::new();

    for line in lines {
        str.push_str(line);
    }

    let result = perstr(str.as_str());
    println!("Result: {result}");
}
