use std::collections::{HashMap, VecDeque};
use std::fs;

pub mod part_2;

fn parse(str: &str) -> HashMap<usize, Vec<usize>> {
    let content: Vec<_> = str.lines().collect();
    let mut num_hash: HashMap<usize, Vec<usize>> = HashMap::new();

    for line in content {
        let split: Vec<_> = line.split('-').collect();
        let first: usize = split[0].parse().unwrap_or(0);

        let second: Vec<_> = split[1]
            .split(',')
            .map(|x| x.parse().unwrap_or(0))
            .collect();

        for num in second {
            let entry_fno = num_hash.entry(first).or_insert(Vec::new());
            entry_fno.push(num);

            let entry_sno = num_hash.entry(num).or_insert(Vec::new());
            entry_sno.push(first);
        }
    }

    num_hash
}

fn proc_graph(num_hash: &mut HashMap<usize, Vec<usize>>) -> usize {
    while num_hash.len() != 1 {
        let min_neighs = num_hash
            .iter()
            .min_by(|x, y| x.1.len().cmp(&y.1.len()))
            .unwrap()
            .1
            .len();

        let to_remove: Vec<_> = num_hash
            .iter()
            .filter(|x| x.1.len() == min_neighs)
            .map(|(k, _)| *k)
            .collect();

        for element in to_remove {
            let removed = num_hash.remove_entry(&element).unwrap();

            for connection in removed.1 {
                let num_hash_entry = num_hash.get_mut(&connection).unwrap();
                num_hash_entry.retain(|x| *x != removed.0);
            }
        }
    }

    let middle: Vec<_> = num_hash.keys().collect();
    *middle[0]
}

fn bfs(graph: &HashMap<usize, Vec<usize>>, root: usize, target: usize) -> usize {
    let mut queue = VecDeque::new();
    let mut visited = HashMap::new();

    visited.insert(root, 0 as usize);
    queue.push_back(root);

    while !queue.is_empty() {
        let curr = queue.pop_front().unwrap();
        let dist = visited[&curr];

        if curr == target {
            break;
        }

        let neighbours = graph.get(&curr).unwrap();

        for neighbour in neighbours {
            if !visited.contains_key(neighbour) {
                visited.insert(*neighbour, dist + 1);
                queue.push_back(*neighbour);
            }
        }
    }

    *visited.get(&target).unwrap()
}

pub fn soln() {
    const FILE_PATH: &str = "src/day6/input.txt";
    let content = fs::read_to_string(FILE_PATH).expect("Error while opening input file");

    let mut wires_map = parse(content.as_str());
    let result = proc_graph(&mut wires_map);

    println!("Result: {}", result);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        let content =
            fs::read_to_string("src/day6/test.txt").expect("could not open test case file");

        let mut wires_map = parse(content.as_str());
        let result = proc_graph(&mut wires_map);

        assert_eq!(result, 6);
    }
}
