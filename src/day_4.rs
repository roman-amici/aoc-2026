use std::{fs::File, io::{BufRead, BufReader}, path::PathBuf};

#[derive(Clone,Copy, Debug, PartialEq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

impl Color {

    fn from_char(c : char) -> Option<Self> {
        match c {
            'r' => Some(Color::Red),
            'o' => Some(Color::Orange),
            'y' => Some(Color::Yellow),
            'g' => Some(Color::Green),
            'b' => Some(Color::Blue),
            'v' => Some(Color::Violet),
            '?' => None,
            _ => panic!("Unknown color {}", c)
        }
    }
}

pub fn run(input_file : PathBuf, part : u8) {
    let value = match part {
        1 => part_1(input_file),
        2 => part_2(input_file),
        _ => {println!("Part {} not implemented", part); return; }
    };

    println!("{}", value);
}

fn read_input(input_file : PathBuf) -> Vec<Vec<Option<Color>>>{
    let file = File::open(input_file).expect("Could not open file.");
    let reader = BufReader::new(file);

    let mut lines : Vec<Vec<Option<Color>>>  = vec![];

    for line in reader.lines() {
        let line = line.expect("Failed to read line");
        lines.push(line.chars().map(|c| Color::from_char(c)).collect());
    }

    lines
}

fn satisfy_prefix(line : &[Option<Color>], prefix : &[Option<Color>]) -> bool {

    //println!("Comparing prefix {:?} to {:?}", prefix, line);
    let mut prefix = prefix.to_vec().clone();

    if line.len() == 0 {
        return true;
    }

    for i in 0..prefix.len() {

        // prefix doesn't fit evenly, this can only happen at the end, we can assume we've completed it.
        if i >= line.len() {
            return true;
        }

        if let Some(line_color) = line[i] {

            // line is c, prefix is c
            if let Some(prefix_color) = prefix[i] {
                if prefix_color != line_color {
                    //println!("Comparison failed");
                    return false;
                } 
            } else {
                    // line is c, prefix is ?
                    prefix[i] = line[i];
            }
        }
    }

    return satisfy_prefix(&line[prefix.len()..], &prefix);

}

fn shortest(line : &Vec<Option<Color>>) -> u64 {
    for p in 1..line.len() {
        let prefix = line[0..p].to_vec();

        if satisfy_prefix(line, &prefix) {
            return p as u64;
        }
    }

    line.len() as u64
}

fn part_1(input_file: PathBuf) -> u64 {
    let input = read_input(input_file);

    input.iter().map(|v| shortest(v)).sum()
}

fn part_2(input_file: PathBuf) -> u64 {
    let input : Vec<Option<Color>> = read_input(input_file).into_iter().flatten().collect();

    shortest(&input)
}