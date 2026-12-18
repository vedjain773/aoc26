use std::collections::{HashMap, VecDeque};
use std::fs;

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
    const FILE_PATH: &str = "inputs/day6.txt";
    let content = fs::read_to_string(FILE_PATH).expect("Error while opening input file");

    let mut wires_map = parse(content.as_str());
    let result = proc_graph(&mut wires_map);

    println!("Result: {}", result);
}

pub fn soln_part_2() {
    const FILE_PATH: &str = "inputs/day6.txt";
    let content = fs::read_to_string(FILE_PATH).expect("Error while opening input file");

    let wires_map = parse(content.as_str());

    let dist_1 = bfs(&wires_map, 520, 2026);
    let dist_2 = bfs(&wires_map, 1321, 2026);

    println!("{dist_1} {dist_2}");

    let initial = [(13, 36), (31, 7), (4, 31)];
    let target = [(47, 30), (29, 59), (56, 35)];

    let mut vec_m = Vec::new();

    vec_m.push([(1, 0), (0, 1)]);
    vec_m.push([(0, -1), (1, 0)]);
    vec_m.push([(-1, 0), (0, -1)]);
    vec_m.push([(0, 1), (-1, 0)]);
    vec_m.push([(-1, 0), (0, 1)]);
    vec_m.push([(1, 0), (0, -1)]);
    vec_m.push([(0, 1), (1, 0)]);
    vec_m.push([(0, -1), (-1, 0)]);

    let mut t = (0, 0);
    let mut M = [(0, 0), (0, 0)];

    for m in vec_m {
        let [a_b, c_d] = m;

        t.0 = target[0].0 - (a_b.0 * initial[0].0 + a_b.1 * initial[0].1);
        t.1 = target[0].1 - (c_d.0 * initial[0].0 + c_d.1 * initial[0].1);

        let mut flag = true;
        for i in 1..initial.len() {
            let ci = initial[i];
            let cf = target[i];

            let cx = a_b.0 * ci.0 + a_b.1 * ci.1 + t.0;
            let cy = c_d.0 * ci.0 + c_d.1 * ci.1 + t.1;

            if cx != cf.0 || cy != cf.1 {
                flag = false;
            }
        }

        if flag {
            M = m;
            break;
        }
    }

    println!("{:?}, {:?}", t, M);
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
