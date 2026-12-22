use std::collections::{HashMap, VecDeque};
use std::fs;
use std::iter::zip;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
struct Point {
    row: usize,
    col: usize,
}

impl Point {
    fn new(i: usize, j: usize) -> Point {
        Point { row: i, col: j }
    }
}

pub mod part_2;

fn check_neighs(grid: &[Vec<char>], map: &mut HashMap<Point, Vec<Point>>, root: &Point) {
    let Point { row, col } = *root;

    let up = Point::new(row - 1, col);
    let down = Point::new(row + 1, col);
    let left = Point::new(row, col - 1);
    let right = Point::new(row, col + 1);

    let valid = vec!['.', 'S', '@'];

    if valid.contains(&grid[row - 1][col]) {
        map.entry(*root).and_modify(|e| e.push(up));
    }

    if valid.contains(&grid[row + 1][col]) {
        map.entry(*root).and_modify(|e| e.push(down));
    }

    if valid.contains(&grid[row][col - 1]) {
        map.entry(*root).and_modify(|e| e.push(left));
    }

    if valid.contains(&grid[row][col + 1]) {
        map.entry(*root).and_modify(|e| e.push(right));
    }
}

fn parse(str: &str) -> (Vec<Vec<char>>, HashMap<Point, Vec<Point>>) {
    let lines: Vec<_> = str
        .lines()
        .map(|x| {
            let char_vec: Vec<_> = x.chars().collect();
            char_vec
        })
        .collect();

    let mut map = HashMap::new();
    let valid = vec!['@', '.', 'S'];

    let rows = lines.len();
    let cols = lines[0].len();

    for i in 0..rows {
        for j in 0..cols {
            if valid.contains(&lines[i][j]) {
                let pt = Point::new(i, j);
                map.entry(pt).or_insert(Vec::new());

                check_neighs(&lines, &mut map, &pt);
            }
        }
    }

    (lines, map)
}

fn bfs(graph: &HashMap<Point, Vec<Point>>, root: Point, target: Point) -> usize {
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

fn proc(grid: &[Vec<char>], map: &HashMap<Point, Vec<Point>>) -> usize {
    let rows = grid.len();
    let cols = grid[0].len();

    let mut robots = Vec::new();
    let mut shelters = Vec::new();

    for i in 0..rows {
        for j in 0..cols {
            match grid[i][j] {
                '@' => robots.push(Point::new(i, j)),
                'S' => shelters.push(Point::new(i, j)),
                _ => (),
            }
        }
    }

    let iter = zip(robots, shelters);
    let mut total = 0;

    for (r_pos, s_pos) in iter {
        let result = bfs(map, r_pos, s_pos);
        total += result;
    }

    total
}

pub fn soln() {
    const FILE_PATH: &str = "src/day10/input.txt";
    let contents = fs::read_to_string(FILE_PATH).expect("Error while opening the file!");

    let (grid, map) = parse(contents.as_str());
    let result = proc(&grid, &map);

    println!("Total: {result}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_1() {
        const FILE_PATH: &str = "src/day10/test_1.txt";
        let contents = fs::read_to_string(FILE_PATH).expect("Error while opening the file!");

        let (grid, map) = parse(contents.as_str());
        let result = proc(&grid, &map);

        assert_eq!(result, 28);
    }

    #[test]
    fn test_2() {
        const FILE_PATH: &str = "src/day10/test_2.txt";
        let contents = fs::read_to_string(FILE_PATH).expect("Error while opening the file!");

        let (grid, map) = parse(contents.as_str());
        let result = proc(&grid, &map);

        assert_eq!(result, 36);
    }

    #[test]
    fn test_3() {
        const FILE_PATH: &str = "src/day10/test_3.txt";
        let contents = fs::read_to_string(FILE_PATH).expect("Error while opening the file!");

        let (grid, map) = parse(contents.as_str());
        let result = proc(&grid, &map);

        assert_eq!(result, 48);
    }
}
