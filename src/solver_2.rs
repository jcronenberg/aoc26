use std::{char, collections::HashMap};

pub fn solve(inputs: String) -> u32 {
    let order: HashMap<char, i8> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let mut cur_pos: i8 = 0;
    let mut res: u32 = 0;
    for c in inputs.trim().chars() {
        let mut new_move: i8 = order[&c] - cur_pos;
        if new_move <= 0 {
            new_move += 6;
        }
        res += new_move as u32;
        cur_pos = order[&c];
    }
    res
}

pub fn solve_max(inputs: String) -> u32 {
    let order: HashMap<i8, char> =
        HashMap::from([(0, 'r'), (1, 'o'), (2, 'y'), (3, 'g'), (4, 'b'), (5, 'v')]);

    let mut available_moves: HashMap<char, usize> = order
        .values()
        .map(|&c| (c, inputs.matches(c).count()))
        .collect();
    let mut cur_pos: i8 = 0;
    let mut res: u32 = 0;
    loop {
        for i in 0..6 {
            let mut new_move: i8 = cur_pos - i;
            if new_move < 0 {
                new_move += 6;
            }
            if available_moves[&order[&new_move]] > 0 {
                *available_moves.get_mut(&order[&new_move]).unwrap() -= 1;
                res += (6 - i) as u32;
                cur_pos = new_move;
                break;
            } else if i >= 5 {
                return res;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve() {
        assert_eq!(solve("roygbv".to_string()), 11);
        assert_eq!(solve("vbgyor".to_string()), 30);
        assert_eq!(solve("vvvvvv".to_string()), 35);
    }

    #[test]
    fn test_solve_max() {
        assert_eq!(solve_max("vrvbvg".to_string()), 33);
        assert_eq!(solve_max("groovyyoyo".to_string()), 55);
        assert_eq!(solve_max("roygbvroygbvroygbv".to_string()), 103);
    }
}
