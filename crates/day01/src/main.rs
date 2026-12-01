use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("failed to read stdin");

    println!("Part 1: {}", day01::part1(&input));
    println!("Part 2: {}", day01::part2(&input));
}
