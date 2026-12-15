use std::{cmp::min, fs};

fn main() {
    let file_path = "./input/example.txt";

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

    println!("{total}");
}
