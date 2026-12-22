use super::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

type Points = Vec<Point>;

fn get_neighbours(graph: &HashMap<Point, Points>, state: &Points) -> Vec<Points> {
    let mut result = vec![Vec::new(); 4];

    for point in state {
        let Point { row, col } = point;
        let neighs = graph.get(point).unwrap();

        if neighs.contains(&Point::new(*row, col - 1)) {
            result[0].push(Point::new(*row, col - 1));
        } else {
            result[0].push(*point);
        }

        if neighs.contains(&Point::new(*row, col + 1)) {
            result[1].push(Point::new(*row, col + 1));
        } else {
            result[1].push(*point);
        }

        if neighs.contains(&Point::new(row - 1, *col)) {
            result[2].push(Point::new(row - 1, *col));
        } else {
            result[2].push(*point);
        }

        if neighs.contains(&Point::new(row + 1, *col)) {
            result[3].push(Point::new(row + 1, *col));
        } else {
            result[3].push(*point);
        }
    }

    result
}

fn a_star(
    graph: &HashMap<Point, Points>,
    start: &Points,
    goal: &Points,
    h: impl Fn(&Points, &Points) -> usize,
) -> Option<usize> {
    let mut open_set = BinaryHeap::new();
    let mut came_from = HashMap::new();

    let mut gscore = HashMap::new();
    gscore.insert(start.clone(), 0usize);

    open_set.push(Reverse((h(start, goal), start.clone())));

    while let Some(Reverse((_curr_fscore, current))) = open_set.pop() {
        if current == *goal {
            return Some(gscore[&current]);
        }

        let neighbours = get_neighbours(graph, &current);

        for neighbour in neighbours {
            let tent_gscore = gscore[&current] + 1;

            if tent_gscore < *gscore.get(&neighbour).unwrap_or(&usize::MAX) {
                came_from.insert(neighbour.clone(), current.clone());
                gscore.insert(neighbour.clone(), tent_gscore);

                open_set.push(Reverse((
                    tent_gscore + h(&neighbour, goal),
                    neighbour.clone(),
                )));
            }
        }
    }

    None
}

fn heuristic(a: &Points, b: &Points) -> usize {
    let mut total = 0;
    let iter = zip(a, b);

    for (a_pt, b_pt) in iter {
        let local_dist = a_pt.row.abs_diff(b_pt.row) + a_pt.col.abs_diff(b_pt.col);
        total = std::cmp::max(total, local_dist);
    }

    total
}

fn proc(grid: &[Vec<char>], map: &HashMap<Point, Points>) -> usize {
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

    a_star(map, &robots, &shelters, heuristic).unwrap_or(0 as usize)
}

pub fn soln() {
    const FILE_PATH: &str = "src/day10/input.txt";
    let contents = fs::read_to_string(FILE_PATH).expect("Error while opening the file!");

    let (grid, map) = parse(contents.as_str());
    let result = proc(&grid, &map);

    println!("Total: {result}");
}
