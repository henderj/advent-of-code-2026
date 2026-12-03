use std::{cmp::Reverse, collections::HashMap};

pub fn part1(input: &str) -> String {
    let char_map = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5)
    ]);
    let nums = input
        .chars()
        .filter_map(|c| char_map.get(&c));

    let mut current = 0;
    let mut total_dist = 0;

    for num in nums {
        let diff : i32 = num - current;
        let dist = if diff == 0 { 6 } else { diff.rem_euclid(6) };
        total_dist += dist;
        current = *num;
    }

    total_dist.to_string()
}

pub fn part2(input: &str) -> String {
    let char_map = HashMap::from([
        ('r', 6),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5)
    ]);
    let mut nums: Vec<i32> = input
        .chars()
        .filter_map(|c| char_map.get(&c).copied())
        .collect();

    nums.sort_by_key(|n| Reverse(*n));

    let mut current = 6;
    let mut total_dist = 0;

    for num in nums {
        let diff : i32 = num - current;
        let dist = if diff == 0 { 6 } else { diff.rem_euclid(6) };
        total_dist += dist;
        current = num;
    }

    total_dist.to_string()
}
