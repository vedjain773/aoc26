use super::*;

fn union(r1: &(i64, i64), r2: &(i64, i64)) -> Option<(i64, i64)> {
    let (a1, b1) = (r1.0.min(r1.1), r1.0.max(r1.1));
    let (a2, b2) = (r2.0.min(r2.1), r2.0.max(r2.1));

    if a1 > b2 || a2 > b1 {
        return None;
    }

    Some((a1.min(a2), b1.max(b2)))
}

fn inter(r1: &(i64, i64), r2: &(i64, i64)) -> Option<(i64, i64)> {
    let (a1, b1) = (r1.0.min(r1.1), r1.0.max(r1.1));
    let (a2, b2) = (r2.0.min(r2.1), r2.0.max(r2.1));

    let start = a1.max(a2);
    let end = b1.min(b2);

    if start > end {
        return None;
    }

    Some((start, end))
}

fn merge_ranges(ranges: &mut Vec<(i64, i64)>) {
    ranges.sort_unstable_by_key(|r| r.0);

    let mut merged: Vec<(i64, i64)> = Vec::new();

    for &(start, end) in ranges.iter() {
        if let Some(last) = merged.last_mut()
            && start <= last.1.saturating_add(1)
        {
            last.1 = last.1.max(end);
            continue;
        }

        merged.push((start, end));
    }

    *ranges = merged;
}

fn rev_inst(inst: &Inst, ranges: &[(i64, i64)]) -> Vec<(i64, i64)> {
    let mut result = Vec::new();

    let (is_add_op, op, inst_cond) = match inst {
        Inst::Add(num, cond) => (true, *num, *cond),
        Inst::Sub(num, cond) => (false, *num, *cond),
    };

    let get_tb = |range: &(i64, i64), num: i64, is_add: bool| -> (i64, i64) {
        if is_add {
            (range.0 - num, range.1 - num)
        } else {
            (num - range.0, num - range.1)
        }
    };

    let get_true = |cond: Cond| -> (i64, i64) {
        match cond {
            Cond::None => (0, 0), // Not possible
            Cond::Greater(comp) => (comp + 1, i64::MAX),
            Cond::Less(comp) => (i64::MIN, comp - 1),
        }
    };

    let get_false = |cond: Cond| -> (i64, i64) {
        match cond {
            Cond::None => (0, 0), // Not possible
            Cond::Greater(comp) => (i64::MIN, comp),
            Cond::Less(comp) => (comp, i64::MAX),
        }
    };

    if inst_cond == Cond::None {
        for range in ranges {
            let tb = get_tb(range, op, is_add_op);
            result.push(tb);
        }

        merge_ranges(&mut result);
        return result;
    }

    for range in ranges {
        let true_branch = inter(&get_tb(range, op, is_add_op), &get_true(inst_cond));

        let false_branch = inter(range, &get_false(inst_cond));

        if true_branch.is_some() && false_branch.is_some() {
            let tb = true_branch.unwrap();
            let fb = false_branch.unwrap();

            match union(&tb, &fb) {
                Some(merge) => result.push(merge),
                None => {
                    result.push(tb);
                    result.push(fb);
                }
            }
        } else {
            if let Some(tb) = true_branch {
                result.push(tb);
            }

            if let Some(fb) = false_branch {
                result.push(fb);
            }
        }
    }

    merge_ranges(&mut result);
    result
}

fn proc(insts: &[Inst], ranges: (i64, i64)) -> Vec<(i64, i64)> {
    let mut result = vec![(ranges.0, ranges.1)];

    for inst in insts {
        result = rev_inst(inst, &result);
    }

    result
}

pub fn soln() {
    const FILE_PATH: &str = "src/day11/input.txt";
    let contents = fs::read_to_string(FILE_PATH).expect("Error while opening the file!");

    let mut inst_vec = parse(contents.as_str());
    inst_vec.reverse();

    let acc: i64 = 2026;
    let ranges = proc(&inst_vec, (acc, acc));
    inst_vec.reverse();

    let count = ranges.iter().fold(0, |acc, x| acc + x.1 + 1 - x.0);
    println!("Total: {count}");
}
