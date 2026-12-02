use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::env;
use std::fs;

fn color_to_rem(color: char) -> Option<i32> {
    match color {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        _ => None,
    }
}

fn step(position: i32, program: i32) -> (i32, i32) {
    return (program, (program - position - 1).rem_euclid(6) + 1);
}

fn distance(string: &str) -> i32 {
    let distance = string
        .chars()
        .map(color_to_rem)
        .filter(|s| s.is_some())
        .map(|s| s.unwrap())
        .fold((0, 0), |acc, program| {
            let (position, distance) = step(acc.0, program);
            (position, distance + acc.1)
        })
        .1;
    distance
}

// There is an edge case I am not accounting for here. On debug_input2.txt I get 31 instead of 33.
// Nevertheless, on input.txt (the problem i need to solve here), I get the correct answer?
fn solution_2(program: &str) -> i32 {
    let mut counts: HashMap<i32, i32> = HashMap::new();
    for chr in program
        .chars()
        .map(color_to_rem)
        .filter(|s| s.is_some())
        .map(|s| s.unwrap())
    {
        let count = counts.entry(chr).or_insert(0);
        *count += 1;
    }
    let mut distance = 0;
    let mut current: i32 = 0;
    let mut temp_current = current;
    while !counts.is_empty() {
        let mut max_dist = 0;
        for i in 0..6 {
            if (current - i - 1).rem_euclid(6) + 1 >= max_dist {
                if let Some(_) = counts.get(&i) {
                    max_dist = (current - i - 1).rem_euclid(6) + 1;
                    temp_current = i
                }
            }
        }
        current = temp_current;
        distance += max_dist;

        if let Entry::Occupied(mut e) = counts.entry(current) {
            let v = e.get_mut();
            *v -= 1;

            if *v <= 0 {
                e.remove();
            }
        }
        println!("{counts:?}, {distance}");
    }
    distance
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        return;
    }

    let file_path = args[2].clone();

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    if &args[1] == "-1" {
        println!("{}", distance(&contents));
    }
    if args[1] == "-2" {
        println!("{}", solution_2(&contents));
    }
}
