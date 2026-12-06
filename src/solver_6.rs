use std::collections::HashMap;

pub fn solve(inputs: String) -> u32 {
    let con_map = create_connections_map(inputs);
    let grid = create_grid(con_map);
    find_grid_center(&grid)
}

pub fn solve_part2(inputs: String, to_find: u32, coords: HashMap<u32, [i32; 2]>) -> [i32; 2] {
    let con_map = create_connections_map(inputs);
    let grid = create_grid(con_map);
    find_pos(&grid, to_find, coords)
}

fn create_connections_map(inputs: String) -> HashMap<u32, Vec<u32>> {
    let mut connections_map: HashMap<u32, Vec<u32>> = HashMap::new();
    for line in inputs.lines() {
        let line = line.trim();
        let split = line.split_once('-').unwrap();
        let key: u32 = split.0.parse().unwrap();
        let values: Vec<u32> = split.1.split(',').map(|i| i.parse().unwrap()).collect();
        if let std::collections::hash_map::Entry::Vacant(e) = connections_map.entry(key) {
            e.insert(values.clone());
        } else {
            connections_map
                .get_mut(&key)
                .unwrap()
                .append(&mut values.clone());
        }
        for value in &values {
            if !connections_map.contains_key(value) {
                connections_map.insert(*value, vec![key]);
            } else {
                if !connections_map[value].contains(&key) {
                    connections_map.get_mut(value).unwrap().push(key);
                }
            }
        }
    }
    connections_map
}

fn create_grid(con_map: HashMap<u32, Vec<u32>>) -> Vec<Vec<u32>> {
    let grid_size: usize = con_map.len().isqrt();
    let mut grid: Vec<Vec<u32>> = Vec::with_capacity(grid_size);
    let mut first_corner: u32 = 0;
    for (key, value) in &con_map {
        if value.len() == 2 {
            first_corner = *key;
            break;
        }
    }
    let mut inserted: Vec<u32> = vec![];
    for x in 0..grid_size {
        grid.push(Vec::with_capacity(grid_size));
        for y in 0..grid_size {
            if x == 0 && y == 0 {
                grid[0].push(first_corner);
                inserted.push(first_corner);
                continue;
            }
            let prev: u32 = if x > 0 {
                grid[x - 1][y]
            } else {
                grid[x][y - 1]
            };
            for possible_connection in &con_map[&prev] {
                if inserted.contains(possible_connection) {
                    continue;
                }
                // if first row we can't check above
                // so we need to insert a side piece
                // also insert side piece at start or end of row
                if y == 0 || x == 0 || x == grid_size - 1 {
                    if con_map[possible_connection].len() != 4 {
                        grid[x].push(*possible_connection);
                        inserted.push(*possible_connection);
                        break;
                    }
                } else if con_map[&grid[x][y - 1]].contains(possible_connection) {
                    grid[x].push(*possible_connection);
                    inserted.push(*possible_connection);
                    break;
                }
            }
        }
    }
    grid
}

// Not my most elegant solution, but it works.
fn find_pos(grid: &[Vec<u32>], to_find: u32, coords: HashMap<u32, [i32; 2]>) -> [i32; 2] {
    let goal_pos: [usize; 2] = find_pos_in_grid(grid, to_find);
    let mut possible_positions: HashMap<[i32; 2], u32> = HashMap::new();
    for (key, value) in coords {
        let key_pos = find_pos_in_grid(grid, key);
        let distance = [
            goal_pos[0] as i32 - key_pos[0] as i32,
            goal_pos[1] as i32 - key_pos[1] as i32,
        ];
        *possible_positions
            .entry([value[0] + distance[0], value[1] + distance[1]])
            .or_insert(0) += 1;
        *possible_positions
            .entry([value[0] - distance[0], value[1] + distance[1]])
            .or_insert(0) += 1;
        *possible_positions
            .entry([value[0] + distance[0], value[1] - distance[1]])
            .or_insert(0) += 1;
        *possible_positions
            .entry([value[0] - distance[0], value[1] - distance[1]])
            .or_insert(0) += 1;
        *possible_positions
            .entry([value[0] + distance[1], value[1] + distance[0]])
            .or_insert(0) += 1;
        *possible_positions
            .entry([value[0] - distance[1], value[1] + distance[0]])
            .or_insert(0) += 1;
        *possible_positions
            .entry([value[0] + distance[1], value[1] - distance[0]])
            .or_insert(0) += 1;
        *possible_positions
            .entry([value[0] - distance[1], value[1] - distance[0]])
            .or_insert(0) += 1;
    }
    let mut maximum: u32 = 0;
    let mut pos: [i32; 2] = [0, 0];
    for (key, value) in possible_positions {
        if value > maximum {
            maximum = value;
            pos = key;
        }
    }
    pos
}

fn find_pos_in_grid(grid: &[Vec<u32>], to_find: u32) -> [usize; 2] {
    for x in 0..grid.len() {
        for (y, value) in grid.iter().enumerate() {
            if value[x] == to_find {
                return [x, y];
            }
        }
    }
    panic!("Couldn't find {to_find} in grid");
}

// Only works for square, but that's all that's needed here
fn find_grid_center(grid: &[Vec<u32>]) -> u32 {
    grid[grid.len() / 2][grid.len() / 2]
}
