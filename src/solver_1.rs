use std::collections::HashMap;

pub fn solve(inputs: String, max: bool) -> u32 {
    let numbers: Vec<u32> = inputs.lines().map(|x| x.parse::<u32>().unwrap()).collect();
    let mut numbers_count: HashMap<u32, u32> = HashMap::new();
    for n in numbers {
        *numbers_count.entry(n).or_default() += 1;
    }
    let mut res: u32 = 1;
    for _ in 0..3 {
        let key;
        if max {
            key = (&numbers_count)
                .into_iter()
                .max_by_key(|(_, v)| *v)
                .map(|(k, _)| k)
                .unwrap()
                .clone();
        } else {
            key = (&numbers_count)
                .into_iter()
                .min_by_key(|(_, v)| *v)
                .map(|(k, _)| k)
                .unwrap()
                .clone();
        }
        res *= key;
        numbers_count.remove(&key).unwrap();
    }
    res
}
