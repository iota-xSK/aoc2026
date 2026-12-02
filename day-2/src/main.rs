use std::collections::HashMap;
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
    return (program, (program - position - 1).rem_euclid(6)+1);
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        return;
    }

    let file_path = args[2].clone();

    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    let distance = contents
        .chars()
        .map(color_to_rem)
        .filter(|s| s.is_some())
        .map(|s| s.unwrap())
        .fold((0, 0), |acc, program| {
            let (position, distance) = step(acc.0, program);
            println!("{}", distance);
            (position, distance + acc.1)
        });

    if &args[1] == "-1" {
        println!("{:?}", distance);
    }
}
