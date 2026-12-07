use std::{
    collections::HashSet,
    fs::File,
    io::{BufRead, BufReader},
    path::PathBuf,
};

pub fn run(input_file: PathBuf, part: u8) {
    let value = match part {
        1 => part_1(input_file),
        2 => part_2(input_file),
        _ => {
            println!("Part {} not implemented", part);
            return;
        }
    };

    println!("{}", value);
}

#[derive(Clone, Copy, Debug)]
enum Operation {
    AddDigit(u32),
    MultiplyBy(u32),
    DivideBy(u32),
    Replace(u32, u32),
    Backspace,
    Octal,
}
impl Operation {
    fn parse(mut i: usize, chars: &[char]) -> (usize, Operation) {
        i += 1;

        match chars[i] {
            'o' => return (i + 3, Operation::Octal),
            'b' => return (i + 4, Operation::Backspace),
            '*' => {
                i += 1;
                let d = chars[i].to_digit(10).expect("Not a digit");
                return (i + 1, Operation::MultiplyBy(d));
            }
            '/' => {
                i += 1;
                let d = chars[i].to_digit(10).expect("Not a digit");
                return (i + 1, Operation::DivideBy(d));
            }
            c if c.is_digit(10) => {
                i += 1;
                let d1 = c.to_digit(10).expect("not a digit");

                if chars[i] == ']' {
                    return (i, Operation::AddDigit(d1));
                } else {
                    i += 2;
                    let d2 = chars[i].to_digit(10).expect("not_a digit");
                    return (i + 1, Operation::Replace(d1, d2));
                }
            }
            _ => panic!("Unexpected char"),
        }
    }

    fn execute(&self, display: &mut Vec<char>) {
        match self {
            Operation::AddDigit(d) => display.push(char::from_digit(*d, 10).expect("not a digit")),
            Operation::MultiplyBy(d) => {
                let num = parse_display(display);
                let new_num = num * (*d as u64);
                assign_display(new_num, display);
            }
            Operation::DivideBy(d) => {
                let num = parse_display(display);
                let new_num = num / (*d as u64);
                assign_display(new_num, display);
            }
            Operation::Replace(d_1, d_2) => {
                let d_1 = char::from_digit(*d_1, 10).expect("not a digit");
                let d_2 = char::from_digit(*d_2, 10).expect("not a digit");
                for c in display.iter_mut() {
                    if *c == d_1 {
                        *c = d_2
                    }
                }
            }
            Operation::Backspace => {
                display.pop();
                if display.len() == 0 {
                    display.push('0');
                }
            }
            Operation::Octal => {
                let num = parse_display(&display);
                let oct_num = format!("{:o}", num);
                display.clear();
                display.extend(oct_num.chars());
            }
        }
    }
}

fn assign_display(num: u64, display: &mut Vec<char>) {
    let str = format!("{}", num);
    display.clear();
    display.extend(str.chars());
}

fn parse_display(display: &[char]) -> u64 {
    let num_str: String = display.iter().collect();
    let num = num_str
        .parse::<u64>()
        .expect("Failed to parse chars as int");
    num
}

fn read_input(input_file: PathBuf) -> Vec<Operation> {
    let file = File::open(input_file).expect("Could not open file.");
    let reader = BufReader::new(file);

    let mut operations = vec![];

    let input = reader
        .lines()
        .nth(0)
        .expect("Failed to read line")
        .expect("Failed to read line");

    let chars: Vec<char> = input.chars().collect();

    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '[' {
            // i should point to ']' after parse operation
            let (i_new, op) = Operation::parse(i, &chars);
            i = i_new;

            operations.push(op);
        }
        i += 1;
    }

    operations
}

fn execute_operations(ops: &[Operation]) -> Option<u64> {
    let mut display = vec!['0'];

    for op in ops {
        op.execute(&mut display);
    }

    if display.len() > 4 {
        return None;
    }

    Some(parse_display(&display))
}

fn execute_permutations(
    num_left: u64,
    op_list: &mut Vec<Operation>,
    operations: &[Operation],
    display_numbers: &mut HashSet<u64>,
) {
    let num = execute_operations(op_list);
    display_numbers.insert(num.unwrap());

    if num_left == 0 {
        return;
    }

    for op in operations {
        op_list.push(*op);
        execute_permutations(num_left - 1, op_list, operations, display_numbers);
        op_list.pop();
    }
}

fn execute_permutations_unbounded(
    op_list: &mut Vec<Operation>,
    operations: &[Operation],
    display_numbers: &mut HashSet<u64>,
) {
    for op in operations {
        op_list.push(*op);

        let num = execute_operations(op_list);

        // Only continue with this prefix if it yielded a new number
        if let Some(num) = num {
            if display_numbers.insert(num) {
                println!("{}", op_list.len());
                execute_permutations_unbounded(op_list, operations, display_numbers);
            }
        }

        op_list.pop();
    }
}

fn max_prefix(max: u64, operations: &[Operation]) -> u64 {
    let mut display_numbers: HashSet<u64> = HashSet::new();

    let mut op_list = vec![];
    execute_permutations(max, &mut op_list, operations, &mut display_numbers);

    display_numbers.iter().sum()
}

fn part_1(input_file: PathBuf) -> u64 {
    let operations = read_input(input_file);

    max_prefix(3, &operations)
}

fn part_2(input_file: PathBuf) -> u64 {
    let operations = read_input(input_file);

    let mut display_numbers: HashSet<u64> = HashSet::new();

    let mut op_list = vec![];
    execute_permutations_unbounded(&mut op_list, &operations, &mut display_numbers);

    display_numbers.iter().sum()
}
