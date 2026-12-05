use std::collections::HashSet;

struct Grid {
    arr: Box<[bool]>,
    width: usize,
    height: usize,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        let arr_length = width * height;
        let arr = std::iter::repeat_with(|| false)
            .take(arr_length)
            .collect::<Box<[bool]>>();
        Self { arr, width, height }
    }

    fn in_bounds(&self, row: usize, col: usize) -> bool {
        row < self.height && col < self.width
    }

    fn index(&self, row: usize, col: usize) -> Option<usize> {
        if self.in_bounds(row, col) {
            Some(row * self.width + col)
        } else { None }
    }

    fn get(&self, row: usize, col: usize) -> Option<bool> {
        self.index(row, col).map(|idx| self.arr[idx])
    }

    fn set(&mut self, row: usize, col: usize, val: bool) -> bool {
        let Some(idx) = self.index(row, col) else {
            return false;
        };
        self.arr[idx] = val;
        true
    }
}

fn parse_into_grid(input: &str) -> Grid {
    let lines = input.lines().collect::<Vec<_>>();
    let width = lines[0].len();
    let height = lines.len();
    let mut grid = Grid::new(width, height);

    for (idx, line) in lines.iter().enumerate() {
        for (c_idx, c) in line.chars().enumerate() {
            let is_tree = c == '#';
            grid.set(idx, c_idx, is_tree);
        }
    }

    grid
}

fn does_square_exist(
    grid: &Grid,
    col: usize,
    row: usize,
    other_tree_col: usize
    ) -> bool {
    let candidate_size = col - other_tree_col;
    let other_row = candidate_size + row;
    if !grid.in_bounds(other_row, col) {
        return false
    }
    grid.get(other_row, col).is_some_and(|is_tree| is_tree)
        && grid.get(other_row, other_tree_col).is_some_and(|is_tree| is_tree)
}

pub fn part1(input: &str) -> String {
    let grid = parse_into_grid(input);

    let mut total_squares = 0;
    for row in 0..grid.height {
        let mut trees_in_row: HashSet<usize> = HashSet::new();
        for col in 0..grid.width {
            if grid.get(row, col).is_some_and(|is_tree| is_tree) {
                for tree_idx in trees_in_row.iter() {
                    if does_square_exist(&grid, col, row, *tree_idx) {
                        total_squares += 1;
                    }
                }
                trees_in_row.insert(col);
            }
        }
    }

    total_squares.to_string()
}

fn does_rotated_square_exist(
    grid: &Grid,
    col: usize,
    row: usize,
    other_tree_row: usize,
    other_tree_col: usize,
) -> bool {
    println!("checking for square: ({}, {}), ({}, {})", row, col, other_tree_row, other_tree_col);
    let candidate_cols = col - other_tree_col; // 3 - 1 = 2
    let candidate_rows = row - other_tree_row; // 4 - 0 = 4
    if candidate_rows > col {
        return false
    }
    let (br_row, br_col) = (row + candidate_cols, col - candidate_rows); // (4 + 2, 3 - 4) = (4, 4)
    if !grid.in_bounds(br_row, br_col) {
        println!("br out of bounds: {}, {}", br_row, br_col);
        return false
    }
    // if candidate_rows > candidate_cols {
    //     return false
    // }
    if (candidate_rows + candidate_cols) > col {
        return false
    }
    let (bl_row, bl_col) = (
        row as isize + (candidate_cols as isize - candidate_rows as isize),
        col - (candidate_rows + candidate_cols)
    ); // (0 + (4 - 0), 4 - (0 + 4)) = (4, 0)
    if bl_row < 0 {
        return false
    }
    if !grid.in_bounds(bl_row as usize, bl_col) {
        println!("bl out of bounds: {}, {}", bl_row, bl_col);
        return false
    }
    println!("checking for square 2");
    let exists = grid.get(br_row, br_col).is_some_and(|is_tree| is_tree)
        && grid.get(bl_row as usize, bl_col).is_some_and(|is_tree| is_tree);
    dbg!(exists);
    exists
}


pub fn part2(input: &str) -> String {
    let grid = parse_into_grid(input);

    let mut total_squares = 0;
    let mut trees: HashSet<(usize, usize)> = HashSet::new();
    for row in 0..grid.height {
        for col in 0..grid.width {
            if grid.get(row, col).is_some_and(|is_tree| is_tree) {
                for (tree_row, tree_col) in trees.iter()
                        .filter(|(_, t_col)| t_col < &col) {
                    if does_rotated_square_exist(&grid, col, row, *tree_row, *tree_col) {
                        total_squares += 1;
                    }
                }
                // dbg!((row, col));
                trees.insert((row, col));
            }
        }
    }

    total_squares.to_string()
}
