use std::collections::HashMap;
use std::fs;

fn proc(str: &str) -> (usize, usize) {
    let numbers = str.lines().map(|x| x.parse::<usize>());
    let mut map = HashMap::new();

    for number in numbers {
        match number {
            Ok(x) => {
                let count = map.entry(x).or_insert(0 as usize);
                *count += 1;
            }
            Err(_err) => println!("Error while parsing integer from string\n"),
        }
    }

    let mut arr: Vec<_> = map.iter().collect();

    arr.sort_by(|a, b| {
        if a.1.cmp(b.1) == std::cmp::Ordering::Equal {
            a.0.cmp(b.0)
        } else {
            a.1.cmp(b.1)
        }
    });

    let size = arr.len();

    let min = arr[0].0 * arr[1].0 * arr[2].0;
    let max = arr[size - 1].0 * arr[size - 2].0 * arr[size - 3].0;

    (max, min)
}

pub fn soln() {
    const FILE_PATH: &str = "src/day1/input.txt";
    let contents = fs::read_to_string(FILE_PATH).expect("Error while opening the file!");

    let result = proc(contents.as_str());
    println!("Result: {}", result.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        const FILE_PATH: &str = "src/day1/test.txt";
        let contents = fs::read_to_string(FILE_PATH).expect("Error while opening the file!");

        let result = proc(contents.as_str());
        assert_eq!(result.0, 186276);
    }
}
