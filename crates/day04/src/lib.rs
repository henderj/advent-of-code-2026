use std::{collections::HashSet, iter::once};

pub fn part1(input: &str) -> String {
    input
        .lines()
        .map(|line| find_shortest_instructions(line))
        .sum::<usize>()
        .to_string()
}

fn find_shortest_instructions(line: &str) -> usize {
    let chars: HashSet<_> = line.chars().filter(|c| *c != '?').collect();
    if chars.len() == 0 {
        println!("{}: {}", line, 1);
        return 1;
    }
    let (_pre, shortest) = try_permutations(line, "", &chars);
    // println!("{}: {} ({})", line, shortest, pre);
    shortest
}

fn try_permutations(line: &str, prefix: &str, chars: &HashSet<char>) -> (String, usize) {
    if do_instructions_fit(line, prefix) || line.len() == prefix.len() {
        return (prefix.to_owned(), prefix.len());
    }
    let mut min_length = line.len();
    let mut min_prefix = line.to_owned();
    for &c in chars {
        let new_prefix: String = prefix.chars().chain(once(c)).collect();
        let (pre, length) = try_permutations(line, &new_prefix, chars);
        if length < min_length {
            min_length = length;
            min_prefix = pre;
        }
    }

    (min_prefix.to_owned(), min_length)
}

fn do_instructions_fit(line: &str, instructions: &str) -> bool {
    if instructions.len() == 0 {
        return false;
    }
    let repeats = line.len() / instructions.len();
    let repeated = instructions.repeat(repeats + 1);
    line.chars().zip(repeated.chars()).all(|(original, test)| {
        original == '?' || original == test
    })
}

pub fn part2(input: &str) -> String {
    part1(input)
}
