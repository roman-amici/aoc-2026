use std::{collections::HashMap, fs::File, io::{BufRead, BufReader}, path::PathBuf};

pub fn run(input_file : PathBuf, part : u8) {
    let value = match part {
        1 => part_1(input_file),
        2 => part_2(input_file),
        _ => {println!("Part {} not implemented", part); return; }
    };

    println!("{}", value);
}

fn read_file_list(input_file : PathBuf) -> Vec<u64>{
    let file = File::open(input_file).expect("Could not open file.");
    let reader = BufReader::new(file);

    reader.lines().filter_map(|line| {
            let line = line.expect("Failed to read line");
            line.parse::<u64>().ok()
    }).collect()
}

fn count_numbers(numbers : &[u64]) -> HashMap<u64, i32>{
    let mut counts = HashMap::new();

    for number in numbers {
        if let Some(count ) = counts.get_mut(number) {
            *count += 1;
        } else {
            counts.insert(*number, 1);
        }
    }

    counts
}

fn part_1(input_file : PathBuf) -> u64 {
    let numbers = read_file_list(input_file);

    let mut counts = count_numbers(&numbers);

    let (key1,max1) = counts.iter().max_by_key(|(_,v)| *v).expect("Max not found");
    let (key1,_max1) = (*key1, *max1);
    counts.remove(&key1);

    let (key2,max2) = counts.iter().max_by_key(|(_,v)| *v).expect("Max not found");
    let (key2,_max2) = (*key2, *max2);
    counts.remove(&key2);

    let (key3,max3) = counts.iter().max_by_key(|(_,v)| *v).expect("Max not found");
    let (key3,_max3) = (*key3, *max3);

    key1 * key2 * key3
}

fn part_2(input_file : PathBuf) -> u64 {
    let numbers = read_file_list(input_file);

    let mut counts = count_numbers(&numbers);

    let (key1,max1) = counts.iter().min_by_key(|(_,v)| *v).expect("Max not found");
    let (key1,_max1) = (*key1, *max1);
    counts.remove(&key1);

    let (key2,max2) = counts.iter().min_by_key(|(_,v)| *v).expect("Max not found");
    let (key2,_max2) = (*key2, *max2);
    counts.remove(&key2);

    let (key3,max3) = counts.iter().min_by_key(|(_,v)| *v).expect("Max not found");
    let (key3,_max3) = (*key3, *max3);

    key1 * key2 * key3
}