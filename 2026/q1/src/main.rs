use std::{collections::HashMap, fs};

fn main() {
    let file_path = "./input/input.txt";

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    let mut hashmap: HashMap<u32, u32> = HashMap::new();
    for line in contents.lines() {
        let num = line.parse::<u32>().unwrap();

        *hashmap.entry(num).or_insert(0) += 1;
    }

    let mut entries: Vec<(&u32, &u32)> = hashmap.iter().collect();
    entries.sort_unstable_by(|a, b| b.1.cmp(a.1));

    let part1 = entries[0].0 * entries[1].0 * entries[2].0;
    println!("{part1}");
    let part2 =
        entries[entries.len() - 1].0 * entries[entries.len() - 2].0 * entries[entries.len() - 3].0;
    println!("{part2}");
}
