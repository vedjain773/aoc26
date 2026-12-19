pub fn soln() {
    const START: usize = 1680;
    const LENGTH: usize = START + 16;
    let mut ch_array: Vec<char> = "spwrnjck".chars().collect();

    let mut i = 0;
    while ch_array.len() < LENGTH {
        let mut to_add: Vec<_> = ch_array[i..2 * i + 1].iter().map(|k| *k).collect();

        to_add.reverse();

        for ch in to_add.iter() {
            ch_array.push(*ch);
        }

        i += 1;
    }

    let mut res_str: String = String::new();

    ch_array[START - 1..LENGTH - 1]
        .iter()
        .for_each(|ch| res_str.push(*ch));

    println!("Password: {res_str}");
}

fn find_n(i: usize, len: usize) -> usize {
    let total = ((i + 1 - len) * 2) as f64;
    let a = 1.0;
    let b = 1.0;
    let c = -total;

    let disc_sq: f64 = b * b - 4.0 * a * c;
    let disc = disc_sq.sqrt();

    let root = (-b + disc) / 2.0;
    root.ceil() as usize
}

fn find_i(i: usize, len: usize) -> usize {
    let n = find_n(i, len);
    let total_len = len + (n * (n + 1)) / 2;
    let k = i - (total_len - n);

    let source = 2 * (n - 1) - k;

    if source >= len {
        return find_i(source, len);
    } else {
        return source;
    }
}

pub fn soln_part_2() {
    const START: usize = 100_000_000_000_000 + 1680;
    const LENGTH: usize = START + 16;
    let ch_array: Vec<char> = "spwrnjck".chars().collect();

    let arr_len = ch_array.len();
    let mut res: String = String::new();

    for i in START - 1..LENGTH {
        let ch_idx = find_i(i, arr_len);
        let ch = ch_array[ch_idx];
        res.push(ch);
    }

    println!("Result: {}", res);
}
