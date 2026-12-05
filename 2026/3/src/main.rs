use std::fs::File;
use std::io::Read;

fn main() {
    let mut input = String::new();
    File::open("input.txt")
        .unwrap()
        .read_to_string(&mut input)
        .unwrap();

    let grid: Vec<Vec<bool>> = input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect();

    part_1(&grid);
}

fn part_1(grid: &[Vec<bool>]) {
    let mut squares = 0;

    for (row_idx, row) in grid.iter().enumerate() {
        for (column_idx, cell) in row.iter().enumerate() {
            if *cell {
                squares += count_squares(grid, row_idx, column_idx);
            }
        }
    }

    println!("part 1: {squares}");
}

fn count_squares(grid: &[Vec<bool>], from_row_idx: usize, from_column_idx: usize) -> usize {
    let mut squares = 0;

    let mut row_idx = from_row_idx;
    let mut column_idx = from_column_idx;

    loop {
        row_idx += 1;
        column_idx += 1;

        if row_idx >= grid.len() || column_idx >= grid[0].len() {
            break;
        }

        if grid[from_row_idx][column_idx]
            && grid[row_idx][from_column_idx]
            && grid[row_idx][column_idx]
        {
            squares += 1;
        }
    }

    squares
}
