fn is_tree(lines: &[Vec<char>], x: i32, y: i32) -> bool {
    if x < 0 || y < 0 || y as usize >= lines.len() {
        return false;
    }
    let line: &Vec<char> = &lines[y as usize];
    (x as usize) < line.len() && line[x as usize] == '#'
}

pub fn solve(inputs: String, allow_rotation: bool) -> u32 {
    let lines: Vec<Vec<char>> = inputs.lines().map(|line| line.chars().collect()).collect();

    let mut trees: Vec<(i32, i32)> = Vec::new();
    for (line_counter, line) in lines.iter().enumerate() {
        for (check_char_i, check_char) in line.iter().enumerate() {
            if *check_char == '#' {
                trees.push((check_char_i as i32, line_counter as i32));
            }
        }
    }

    let mut res: u32 = 0;
    for tree_counter in 0..trees.len() {
        let tree1: (i32, i32) = trees[tree_counter];
        for tree2 in trees.iter().skip(tree_counter + 1) {
            let side: (i32, i32) = (tree2.0 - tree1.0, tree2.1 - tree1.1);
            if side.0 <= 0 || (!allow_rotation && side.1 != 0) {
                continue;
            }
            if is_tree(&lines, tree1.0 - side.1, tree1.1 + side.0)
                && is_tree(&lines, tree2.0 - side.1, tree2.1 + side.0)
            {
                res += 1;
            }
        }
    }
    res
}
