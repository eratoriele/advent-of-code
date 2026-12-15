use std::{cmp::min, fs};

fn main() {
    let file_path = "./input/input.txt";

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    let mut tree_map: Vec<Vec<bool>> = Vec::new();
    for line in contents.lines() {
        let trimmed = line.trim();
        tree_map.push(trimmed.chars().map(|ch| ch == '#').collect());
    }

    let size = tree_map.len();

    let mut total = 0;

    for x in 0..size {
        for y in 0..size {
            if tree_map[x][y] {
                let max_length = min(size - x, size - y);
                for square_size in 1..max_length {
                    if tree_map[x + square_size][y]
                        && tree_map[x][y + square_size]
                        && tree_map[x + square_size][y + square_size]
                    {
                        total += 1;
                    }
                }
            }
        }
    }

    for x in 0..size {
        for y in 0..size {
            if tree_map[x][y] {
                for x_change in 1..=(size - x) {
                    'outer: for y_change in 1..=(size - y) {
                        let corners: [(i32, i32); 3] = [
                            ((x + x_change) as i32, (y + y_change) as i32),
                            (
                                (x + x_change + y_change) as i32,
                                (y + y_change) as i32 - x_change as i32,
                            ),
                            ((x + y_change) as i32, (y as i32 - x_change as i32)),
                        ];
                        for corner in corners {
                            if corner.0 < 0
                                || corner.0 as usize >= size
                                || corner.1 < 0
                                || corner.1 as usize >= size
                            {
                                continue 'outer;
                            }
                        }

                        let corner_values = (
                            tree_map.get(corners[0].0 as usize).is_some_and(|row| {
                                row.get(corners[0].1 as usize).is_some_and(|&res| res)
                            }),
                            tree_map.get(corners[1].0 as usize).is_some_and(|row| {
                                row.get(corners[1].1 as usize).is_some_and(|&res| res)
                            }),
                            tree_map.get(corners[2].0 as usize).is_some_and(|row| {
                                row.get(corners[2].1 as usize).is_some_and(|&res| res)
                            }),
                        );

                        if corner_values.0 && corner_values.1 && corner_values.2 {
                            total += 1;
                        }
                    }
                }
            }
        }
    }

    println!("{total}");
}
