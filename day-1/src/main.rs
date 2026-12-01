use std::env;
use std::fs;
use std::collections::HashMap;

#[derive(Clone, Copy)]
struct Occurance {
    id: u32,
    count: u32,
}

fn shift_if_bigger(new: Occurance, old1: &mut Occurance, old2: &mut Occurance, old3: &mut Occurance) {
    if new.count > old1.count {
        *old3 = *old2;
        *old2 = *old1;
        *old1 = new;

        return;
    }
    if new.count > old2.count {
        *old3 = *old2;
        *old2 = new;

        return;
    }
    if new.count > old3.count {
        *old3 = new;

        return;
    }
}

fn shift_if_smaller(new: Occurance, old1: &mut Occurance, old2: &mut Occurance, old3: &mut Occurance) {
    if new.count < old1.count {
        *old3 = *old2;
        *old2 = *old1;
        *old1 = new;

        return;
    }
    if new.count < old2.count {
        *old3 = *old2;
        *old2 = new;

        return;
    }
    if new.count < old3.count {
        *old3 = new;

        return;
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let file_path;

    if args.len() != 3 {
        return;
    }


    file_path = args[2].clone();

    let contents = fs::read_to_string(file_path)
        .expect("Should have been able to read the file");

    let mut occurances = HashMap::new();

    for line in contents.lines() {
        let occurance = occurances.entry(line).or_insert(0);
        *occurance += 1;
    }

    if &args[1] == "-b" {
        let mut old1 = Occurance {
            id: 0,
            count:0
        };
        let mut old2 = Occurance {
            id: 0,
            count:0
        };
        let mut old3 = Occurance {
            id: 0,
            count:0
        };

        for (id, n) in occurances {
            shift_if_bigger(Occurance{id: id.parse().expect("couldn't parse"), count: n}, &mut old1, &mut old2, &mut old3);
        }

        println!("{}", old1.id*old2.id*old3.id);
    } else if &args[1] == "-s" {
        let mut old1 = Occurance {
            id: 0,
            count:u32::MAX
        };
        let mut old2 = Occurance {
            id: 0,
            count:u32::MAX
        };
        let mut old3 = Occurance {
            id: 0,
            count:u32::MAX
        };

        for (id, n) in occurances {
            shift_if_smaller(Occurance{id: id.parse().expect("couldn't parse"), count: n}, &mut old1, &mut old2, &mut old3);
        }

        println!("{}", old1.id*old2.id*old3.id);
    }
}
