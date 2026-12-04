struct Grid {
    array: Box[bool],
    width: u32,
    height: u32,
}

impl Grid {
    pub fn new(width: u32, height: u32) -> Self {

    }

    fn in_bounds(&self, row u32, col u32) -> bool {
        row < self.height && col < self.width
    }

    fn index(&self, row u32, col u32) -> Option<u32> {
        if in_bounds(row, col) {
            row * self.width + col
        } else { None }
    }

    fn get(&self, row u32, col u32) -> Option<bool> {
        self.index(row, col).map(|idx| self.array[idx])
    }

    fn set(&mut self, row u32, col u32, val bool) -> bool {
        let idx = self.index(row, col);
        if idx == None {
            return false
        }
        self.array[idx] = val;
        true
    }
}

pub fn part1(input: &str) -> String {

}

pub fn part2(input: &str) -> String {
    part1(input)
}
