pub fn solve(inputs: String, part2: bool) -> u32 {
    // let _ = (inputs, part2);
    let ops: Vec<String> = inputs
        .trim_end()
        .split(' ')
        .map(|s| s.replace("[", "").replace("]", ""))
        .collect();

    if !part2 {
        // 10000 max value should be enough to not hit it
        press_buttons_with_max(&ops, 3, 10000).iter().sum()
    } else {
        // 1000 steps should be enough, if it's more it would take insanely long anyway
        // and more optimization would be required.
        press_buttons_with_max(&ops, 1000, 10000).iter().sum()
    }
}

fn press_buttons_with_max(ops: &Vec<String>, max_steps: u32, max_value: u32) -> Vec<u32> {
    let mut res: Vec<u32> = vec![];

    // First calc where we can discard several, since they aren't valid as first
    let mut new_numbers: Vec<u32> = do_calc(vec![
        ops.iter()
            .filter(|op| *op != "oct" && *op != "bksp" && !op.contains("*") && !op.contains("/"))
            .map(|s| s.to_string())
            .collect(),
    ]);

    // Already did the first step above
    for _ in 0..max_steps - 1 {
        let mut new_ops: Vec<Vec<String>> = vec![];
        for op in ops {
            for n in &new_numbers {
                new_ops.push(vec![format!("{n}").to_string(), op.to_string()]);
            }
        }
        new_numbers = do_calc(new_ops);
        new_numbers.retain(|n| n / max_value == 0);
        new_numbers.retain(|n| !res.contains(n));
        res.append(&mut new_numbers.clone());
        res.sort_unstable();
        res.dedup();
        if new_numbers.is_empty() {
            break;
        }
    }
    res
}

fn do_calc(instructions: Vec<Vec<String>>) -> Vec<u32> {
    let mut res: Vec<u32> = vec![];
    for instruction in instructions {
        let mut tmp_res: u32 = 0;
        for op in instruction {
            if op.starts_with('*') {
                tmp_res *= op.replace("*", "").parse::<u32>().unwrap();
            } else if op.starts_with('/') {
                tmp_res /= op.replace("/", "").parse::<u32>().unwrap();
            } else if op.contains("->") {
                let str_tmp_res = format!("{}", tmp_res);
                let operands = op.split_once("->").unwrap();
                tmp_res = str_tmp_res.replace(operands.0, operands.1).parse().unwrap();
            } else if op == "oct" {
                tmp_res = format!("{tmp_res:o}").parse().unwrap();
            } else if op == "bksp" {
                if tmp_res < 10 {
                    tmp_res = 0;
                } else {
                    tmp_res /= 10;
                }
            } else {
                tmp_res = format!("{tmp_res}{op}").parse().unwrap();
            }
        }
        if !res.contains(&tmp_res) {
            res.push(tmp_res);
        }
    }
    res
}
