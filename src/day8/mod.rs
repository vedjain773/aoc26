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
