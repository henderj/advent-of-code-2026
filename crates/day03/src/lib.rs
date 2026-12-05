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

pub fn part1(input: &str) -> String {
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

    let mut total_squares = 0;
    for row in 0..height {
        let mut trees_in_row: HashSet<usize> = HashSet::new();
        for col in 0..width {
            if grid.get(row, col).expect("out of bounds") {
                for tree_idx in trees_in_row.iter() {
                    let candidate_size = col - tree_idx;
                    let other_row = candidate_size + row;
                    if grid.in_bounds(other_row, col) {
                        let square_exists = grid.get(other_row, col).is_some_and(|is_tree| is_tree)
                            && grid.get(other_row, *tree_idx).is_some_and(|is_tree| is_tree);
                        if square_exists {
                            total_squares += 1;
                        }
                    }
                }
                trees_in_row.insert(col);
            }
        }
    }

    total_squares.to_string()
}

pub fn part2(input: &str) -> String {
    part1(input)
}
