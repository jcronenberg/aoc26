fn is_tree(lines: &Vec<Vec<char>>, x: i32, y: i32) -> bool {
    if x < 0 || y < 0 || y as usize >= lines.len() {
        return false;
    }
    let line: &Vec<char> = &lines[y as usize];
    (x as usize) < line.len() && line[x as usize] == '#'
}

pub fn solve(inputs: String, allow_rotation: bool) -> u32 {
    let lines: Vec<Vec<char>> = inputs.lines().map(|line| line.chars().collect()).collect();

    let mut trees: Vec<(i32, i32)> = Vec::new();
    for line_counter in 0..lines.len() {
        let line: &Vec<char> = &lines[line_counter];
        for check_char in 0..line.len() {
            if line[check_char] == '#' {
                trees.push((check_char as i32, line_counter as i32));
            }
        }
    }

    let mut res: u32 = 0;
    for tree_counter in 0..trees.len() {
        let tree1: (i32, i32) = trees[tree_counter];
        for tree_counter2 in tree_counter + 1..trees.len() {
            let tree2: (i32, i32) = trees[tree_counter2];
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test() {
        let input = "#...#
.....
.....
.....
#...#";
        assert_eq!(solve(input.to_string(), false), 1);

        let input = ".#..#
.....
.....
.#..#
.....";
        assert_eq!(solve(input.to_string(), false), 1);

        let input = ".....
.....
.##..
.##..
.....";
        assert_eq!(solve(input.to_string(), false), 1);

        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(solve(input.to_string(), false), 1);

        let input = "#..#
.##.
.##.
#..#";
        assert_eq!(solve(input.to_string(), false), 2);

        let input = "#...#
.....
..#.#
.....
#.#.#";
        assert_eq!(solve(input.to_string(), false), 2);

        let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        assert_eq!(solve(input.to_string(), false), 2);

        let input = ".##..
.##.#
.....
#.##.
..##.";
        assert_eq!(solve(input.to_string(), false), 2);

        let input = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(solve(input.to_string(), false), 5);

        let input = "#####
#####
#####
#####
#####";
        assert_eq!(solve(input.to_string(), false), 30);
    }

    #[test]
    fn test_rotated() {
        let input = "#...#
.....
.....
.....
#...#";
        assert_eq!(solve(input.to_string(), true), 1);

        let input = ".#...
....#
.....
#....
...#.";
        assert_eq!(solve(input.to_string(), true), 1);

        let input = "..#..
.....
#...#
.....
..#..";
        assert_eq!(solve(input.to_string(), true), 1);

        let input = "..#..
.....
#...#
.....
..#..
";
        assert_eq!(solve(input.to_string(), true), 1);

        let input = "....#..
.......
#......
.......
......#
.......
..#....";
        assert_eq!(solve(input.to_string(), true), 1);

        let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        assert_eq!(solve(input.to_string(), true), 6);

        let input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        assert_eq!(solve(input.to_string(), true), 6);

        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(solve(input.to_string(), true), 5);

        let input = "#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(solve(input.to_string(), true), 196);
    }
}
