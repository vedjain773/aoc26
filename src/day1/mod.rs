use std::collections::HashMap;
use std::fs;

pub fn soln() {
    const FILE_PATH: &str = "inputs/day1.txt";
    let contents = fs::read_to_string(FILE_PATH).expect("Error while opening the file!");

    let numbers = contents.lines().map(|x| x.parse::<u32>());
    let mut map = HashMap::new();

    for number in numbers {
        match number {
            Ok(x) => {
                let count = map.entry(x).or_insert(0);
                *count += 1;
            }
            Err(_err) => println!("Error while parsing integer from string\n"),
        }
    }

    let mut arr: Vec<_> = map.iter().collect();

    arr.sort_by(|a, b| {
        if b.1.cmp(a.1) == std::cmp::Ordering::Equal {
            b.0.cmp(a.0)
        } else {
            b.1.cmp(a.1)
        }
    });

    let prod = arr[0].0 * arr[1].0 * arr[2].0;

    let size = arr.len();
    let prod_min = arr[size - 1].0 * arr[size - 2].0 * arr[size - 3].0;

    println!("Product: {prod} {prod_min}");
}
