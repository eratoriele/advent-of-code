use std::{
    collections::{HashMap, HashSet},
    fs,
};

fn main() {
    let file_path = "./input/input.txt";

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    let mut map: HashMap<u32, HashSet<u32>> = HashMap::new();
    for line in contents.lines().map(|l| l.trim()) {
        let sections: Vec<&str> = line.split('-').collect();
        let left = sections[0].parse::<u32>().unwrap();
        let right = sections[1]
            .split(',')
            .map(|s| s.parse::<u32>().unwrap())
            .collect::<HashSet<u32>>();
        let val = map.entry(left).or_default();
        val.extend(right.clone());
        for right_elem in right {
            let val = map.entry(right_elem).or_default();
            val.insert(left);
        }
    }

    while map.len() > 1 {
        let delete_list: Vec<u32> = map
            .iter()
            .filter(|(_, vec)| vec.len() < 4)
            .map(|(id, _)| *id)
            .collect();
        for d in &delete_list {
            map.remove(d);
        }
        for m in map.values_mut() {
            for d in &delete_list {
                m.remove(d);
            }
        }
    }

    println!("{map:?}");
}
