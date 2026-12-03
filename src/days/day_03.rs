use std::io::{BufWriter, Write};

use aoclib_rs::{prep_io, printwriteln};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cell {
    Empty,
    Tree,
}

impl From<char> for Cell {
    fn from(c: char) -> Self {
        match c {
            '.' => Cell::Empty,
            '#' => Cell::Tree,
            _ => panic!("invalid input: {}", c),
        }
    }
}

pub fn run(example: bool) {
    let mut contents = String::new();
    let (mut writer, contents) = prep_io(&mut contents, 3, example).unwrap();

    let grid: Vec<Vec<Cell>> = contents
        .iter()
        .map(|row| row.chars().map(Cell::from).collect())
        .collect();

    part1(&mut writer, &grid);
}

fn part1<W: Write>(writer: &mut BufWriter<W>, grid: &[Vec<Cell>]) {
    let mut squares = 0;
    grid.iter().enumerate().for_each(|(y, row)| {
        row.iter().enumerate().for_each(|(x, cell)| {
            if *cell == Cell::Tree {
                // This is the top-left corner of a potential square or set of squares.
                squares += find_squares(grid, y, x);
            }
        })
    });

    printwriteln!(writer, "{}", squares).unwrap();
}

fn find_squares(grid: &[Vec<Cell>], row: usize, col: usize) -> i64 {
    if col == grid[row].len() - 1 {
        return 0;
    }

    let mut squares = 0;
    for x in (col + 1)..grid[row].len() {
        if grid[row][x] == Cell::Tree {
            // This is the top-right corner of a potential square.
            if verify_square(grid, row, col, x - col) {
                squares += 1;
            }
        }
    }

    squares
}

fn verify_square(grid: &[Vec<Cell>], row: usize, col: usize, side_len: usize) -> bool {
    row + side_len < grid.len()
        && grid[row + side_len][col] == Cell::Tree
        && grid[row + side_len][col + side_len] == Cell::Tree
}
