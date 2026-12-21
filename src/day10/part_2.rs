use super::*;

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

fn bfs_col(graph: &HashMap<Point, Points>, root: &Points, target: &Points) -> usize {
    let mut queue = VecDeque::new();
    let mut visited = HashMap::new();

    visited.insert(root.clone(), 0 as usize);
    queue.push_back(root.clone());

    while !queue.is_empty() {
        let curr = queue.pop_front().unwrap();
        let dist = visited[&curr];

        if curr == *target {
            break;
        }

        let neighbours = get_neighbours(graph, &curr);

        for neighbour in neighbours {
            if !visited.contains_key(&neighbour) {
                visited.insert(neighbour.clone(), dist + 1);
                queue.push_back(neighbour);
            }
        }
    }

    *visited.get(target).unwrap()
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

    bfs_col(map, &robots, &shelters)
}

pub fn soln() {
    const FILE_PATH: &str = "src/day10/input.txt";
    let contents = fs::read_to_string(FILE_PATH).expect("Error while opening the file!");

    let (grid, map) = parse(contents.as_str());
    let result = proc(&grid, &map);

    println!("Total: {result}");
}
