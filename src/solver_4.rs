pub fn solve(mut inputs: String, part2: bool) -> u32 {
    if part2 {
        inputs = inputs.replace("\n", "");
    }
    find_barcodes(inputs)
}

pub fn find_barcodes(inputs: String) -> u32 {
    let mut res: u32 = 0;
    for line in inputs.lines() {
        let line = line.as_bytes();

        'window_loop: for window_size in 1..line.len() + 1 {
            let mut window: Vec<u8> = line[..window_size].to_vec();

            // div_ceil because otherwise it can miss chars
            for window_offset in 0..line.len().div_ceil(window_size) {
                for (inner_offset, window_inner) in window.iter_mut().enumerate().take(window_size)
                {
                    let line_pos = window_offset * window_size + inner_offset;
                    // Need to exit early because div_ceil could count over
                    if line_pos >= line.len() {
                        break;
                    }

                    if line[line_pos] == b'?' || *window_inner == line[line_pos] {
                        continue;
                    }
                    if *window_inner == b'?' {
                        *window_inner = line[line_pos];
                    } else {
                        continue 'window_loop;
                    }
                }
            }
            res += window_size as u32;
            break;
        }
    }
    res
}
