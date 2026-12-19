use std::{
    collections::{BTreeSet, HashSet},
    fs,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Ord, PartialOrd)]
enum Operation {
    Press(u8),
    Multiply(u8),
    Divide(u8),
    Change(u8, u8),
    Octal,
    Backspace,
    None,
}

fn do_operation(start: u64, op: Operation) -> u64 {
    let res = match op {
        Operation::Press(n) => start * 10 + (n as u64),
        Operation::Multiply(n) => start * (n as u64),
        Operation::Divide(n) => start.div_euclid(n as u64),
        Operation::Change(p, n) => start
            .to_string()
            .chars()
            .map(|digit| {
                let d = digit as u8 - 48;
                if d == p { n } else { d }
            })
            .collect::<Vec<u8>>()
            .iter()
            .fold(0, |acc, &d| acc * 10 + u64::from(d)),
        Operation::Octal => format!("{start:o}").parse().unwrap(),
        Operation::Backspace => start.div_euclid(10),
        Operation::None => start,
    };
    if res > 9999 { start } else { res }
}

fn main() {
    let file_path = "./input/input.txt";

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");
    let operations: Vec<Operation> = contents
        .trim()
        .split(' ')
        .map(|oper| {
            let mut chars = oper.chars();
            chars.next(); // this is [
            let first = chars.next().unwrap();
            match first {
                'o' => Operation::Octal,
                'b' => Operation::Backspace,
                '/' => Operation::Divide(chars.next().unwrap() as u8 - 48),
                '*' => Operation::Multiply(chars.next().unwrap() as u8 - 48),
                first => {
                    if chars.next().unwrap() != ']' {
                        chars.next(); // this is >
                        Operation::Change(first as u8 - 48, chars.next().unwrap() as u8 - 48)
                    } else {
                        Operation::Press(first as u8 - 48)
                    }
                }
            }
        })
        .collect();

    let mut totals: HashSet<(u64, Operation)> = HashSet::new();
    let mut current: BTreeSet<(u64, Operation)> = BTreeSet::new();
    for op in &operations {
        current.insert((0, *op));
    }
    while let Some(first) = current.pop_first() {
        let oped = do_operation(first.0, first.1);
        for op in &operations {
            let newop = (oped, *op);
            if !totals.contains(&newop) {
                totals.insert(first);
                current.insert(newop);
            }
        }
    }

    let totals: HashSet<u64> = totals.into_iter().map(|(t, _)| t).collect();

    println!("{}", totals.iter().sum::<u64>());
}
