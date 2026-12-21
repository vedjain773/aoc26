use super::*;

pub fn soln() {
    const FILE_PATH: &str = "src/day6/input.txt";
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
