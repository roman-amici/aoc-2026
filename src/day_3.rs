use std::{fs::File, io::{BufRead, BufReader}, path::PathBuf};

type Grid = Vec<Vec<bool>>;

pub fn run(input_file : PathBuf, part : u8) {
    let value = match part {
        1 => part_1(input_file),
        2 => part_2(input_file),
        _ => {println!("Part {} not implemented", part); return; }
    };

    println!("{}", value);
}

fn read_grid(input_file : PathBuf) -> Grid{
    let file = File::open(input_file).expect("Could not open file.");
    let reader = BufReader::new(file);

    let mut grid : Grid  = vec![];

    for line in reader.lines() {
        let line = line.expect("Failed to read line");
        grid.push(line.chars().map(|c| match c {
            '#' => true,
            _ => false
        }).collect());
    }

    let expected_length = grid[0].len();
    if !grid.iter().map(|row| row.len()).all(|c| c == expected_length) {
        panic!("Not all rows are the same length")
    }

    grid
}

fn safe_get(i : usize, j : usize, grid : &Grid) -> bool {
    if i >= grid.len() {
        return false
    }

    if j >= grid[i].len() {
        return false;
    }

    grid[i][j]
}

fn safe_get_signed(i : isize, j : isize, grid : &Grid) -> bool {
    if i < 0 {
        return false;
    }
    if j < 0 {
        return false;
    }

    return safe_get(i as usize, j as usize, grid);
}

fn count_corners(i :usize, j: usize, grid : &Grid) -> u64 {

    let mut count = 0;

    for j_probe in (j+1)..(grid[i].len()) {

        let diff = j_probe - j;

        if grid[i][j_probe] && safe_get(i + diff, j, grid)
        && safe_get(i + diff, j_probe, grid) {
            count += 1;
        }
    }

    count
}

fn part_1(input_file : PathBuf) -> u64 {
    let grid = read_grid(input_file);

    let mut count = 0;
    for (i,row) in grid.iter().enumerate() {
        for (j, item) in row.iter().enumerate() {
            if *item {
                count += count_corners(i,j,&grid);
            }
        }
    }

    count
}

fn part_2(input_file : PathBuf) -> u64 {
    let grid = read_grid(input_file);

    let mut count = 0;
    for i in 0..grid.len() {
        for j in 0..grid.len() {
            if grid[i][j] {
                count += count_rotated_squares(i,j,&grid);
            }
        }
    }

    count
}



fn count_rotated_squares(i: usize, j: usize, grid: &Grid) -> u64 {
    let mut count = 0;
    for i_search in i..grid.len() {
        for j_search in (j+1)..grid[i].len() {
            if grid[i_search][j_search] {
                let diff_j = (j_search as isize) - (j as isize);
                let diff_i = (i_search as isize) - (i as isize);

                let i_left = i as isize + diff_j;
                let j_left = j as isize - diff_i;
                if safe_get_signed(i_left, j_left, grid) &&
                    safe_get_signed(i_left + diff_i, j_left + diff_j, grid) {
                    count += 1;
                }
            }
        }
    }

    count
}