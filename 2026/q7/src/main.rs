use std::{
    collections::{HashMap, VecDeque},
    fs,
};

#[derive(Debug)]
enum Relation {
    From { name: String, x: i32, y: i32 },
    Between(String, String),
}

fn main() {
    let file_path = "./input/input.txt";

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    let mut locations: HashMap<String, (i32, i32)> = HashMap::new();
    let mut relations: VecDeque<(String, Relation)> = VecDeque::new();

    for line in contents.lines().map(|l| l.trim()) {
        let mut sections = line.split(' ');
        let name = sections.next().unwrap().to_string();
        sections.next(); // This is always 'is'
        let third = sections.next().unwrap();
        match third {
            "at" => {
                let coords: Vec<i32> = sections
                    .next()
                    .unwrap()
                    .split(',')
                    .map(|c| c.parse::<i32>().unwrap())
                    .collect();
                locations.insert(name, (coords[0], coords[1]));
            }
            "between" => {
                let first = sections.next().unwrap().to_string();
                sections.next(); // 'and'
                let second = sections.next().unwrap().to_string();
                relations.push_back((name, Relation::Between(first, second)));
            }
            _ => {
                let coords: Vec<i32> = third
                    .split(',')
                    .map(|c| c.parse::<i32>().unwrap())
                    .collect();
                sections.next(); // 'from'
                let target = sections.next().unwrap().to_string();
                relations.push_back((
                    name,
                    Relation::From {
                        name: target,
                        x: coords[0],
                        y: coords[1],
                    },
                ));
            }
        }
    }

    while !relations.is_empty() {
        let (name, relation) = relations.pop_front().unwrap();
        match relation {
            Relation::From { name: target, x, y } => {
                if let Some(related) = locations.get(&target) {
                    locations.insert(name, (related.0 + x, related.1 + y));
                } else {
                    //insert at the end to try again later
                    relations.push_back((name, Relation::From { name: target, x, y }));
                }
            }
            Relation::Between(left, right) => {
                if let (Some(left), Some(right)) = (locations.get(&left), locations.get(&right)) {
                    locations.insert(name, ((left.0 + right.0) / 2, (left.1 + right.1) / 2));
                } else {
                    //insert at the end to try again later
                    relations.push_back((name, Relation::Between(left, right)));
                }
            }
        }

        if locations.contains_key("SHOVEL") {
            break;
        }
    }

    println!("{:?}", locations.get("SHOVEL"));
}
