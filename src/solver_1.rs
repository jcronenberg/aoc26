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

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#;

    #[test]
    fn test_max() {
        assert_eq!(solve(EXAMPLE_INPUT.to_string(), true), 186276);
    }

    #[test]
    fn test_min() {
        assert_eq!(solve(EXAMPLE_INPUT.to_string(), false), 193050);
    }
}
