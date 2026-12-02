use std::{collections::HashMap, fs::File, io::{BufRead, BufReader}, path::PathBuf};

#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

impl Color {

    fn to_number(&self) -> i8 {
        match self {
            Color::Red => 0,
            Color::Orange => 1,
            Color::Yellow => 2,
            Color::Green => 3,
            Color::Blue => 4,
            Color::Violet => 5,
        }
    }

    fn from_char(c : char) -> Self {
        match c {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => panic!("Unknown color {}", c)
        }
    }

    fn distance(start : Color, end : Color) -> u8 {
        let start_n = start.to_number();
        let end_n = end.to_number();

        let d = end_n - start_n;

        if d <= 0 {
            (6 + d) as u8
        } else {
            d as u8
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

fn read_file_list(input_file : PathBuf) -> Vec<char>{
    let file = File::open(input_file).expect("Could not open file.");
    let reader = BufReader::new(file);

    let s = reader.lines().nth(0).expect("Line not read").expect("Error reading line");

    s.chars().collect()
}

fn part_1(input_file : PathBuf) -> u64 {
    let program = read_file_list(input_file)
        .into_iter()
        .map(|c| Color::from_char(c));

    let mut location = Color::Red;
    let mut distance = 0 as u64;
    for next_location in program {
        let d = Color::distance(location, next_location) as u64;
        //println!("{:?}->{:?} {} + {} = {}", location, next_location, distance, d, distance + d);
        distance += d;
        location = next_location;
    }

    distance
}

fn calculate_distances(color : Color) -> [(Color,u8); 6] {
    let mut array = [
        (Color::Red, 0), 
        (Color::Orange, 0), 
        (Color::Yellow, 0), 
        (Color::Green, 0), 
        (Color::Blue, 0), 
        (Color::Violet, 0)];

    for (c,d) in array.iter_mut() {
        *d = Color::distance(color, *c);
    }

    array.sort_by(|(_,v1),(_,v2)| v2.cmp(v1));

    array
}

fn get_color_counts(program : impl Iterator<Item=Color>) -> HashMap<Color,u64> {

    let mut color_counts : HashMap<Color, u64> = HashMap::new();

    for color in program {
        if let Some(count) = color_counts.get_mut(&color) {
            *count += 1;
        } else {
            color_counts.insert(color, 1);
        }
    }
    color_counts
}

fn part_2(input_file : PathBuf) -> u64 {
    let chars = read_file_list(input_file);
    let mut program_length = chars.len();
    let program = chars
        .into_iter()
        .map(|c| Color::from_char(c));


    let mut color_counts = get_color_counts(program);

    let mut location = Color::Red;
    let mut total_distance = 0 as u64;

    while program_length > 0 {
        for (color,distance) in calculate_distances(location) {
            if let Some(count) = color_counts.get_mut(&color) && *count > 0 {
                //println!("{:?}->{:?} {} + {} = {}", location, color, total_distance, distance, total_distance + distance as u64);
                total_distance += distance as u64;
                *count -= 1;
                program_length -= 1;
                location = color;


                // Next color will always be the current color (if any)
                total_distance += Color::distance(color, color) as u64 * (*count);
                program_length -= (*count) as usize;

                *count = 0;

                break;
            }
        }
    }

    total_distance
}
