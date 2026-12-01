use std::{cmp::Reverse, collections::HashMap};

pub fn part1(input: &str) -> String {
    let nums: Vec<i32> = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter_map(|line| line.parse::<i32>().ok())
        .collect();

    let mut freq: HashMap<i32, usize> = HashMap::new();
    for num in nums {
        *freq.entry(num).or_insert(0) += 1;
    }

    let mut pairs: Vec<(i32, usize)> = freq.into_iter().collect();
    pairs.sort_by_key(|&(num, freq)| (Reverse(freq), num));

    let top_three: Vec<i32> = pairs
        .into_iter()
        .take(3)
        .map(|(key, _)| key)
        .collect();

    let product: i32 = top_three.iter().product();

    product.to_string()
}

pub fn part2(input: &str) -> String {
    let nums: Vec<i32> = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .filter_map(|line| line.parse::<i32>().ok())
        .collect();

    let mut freq: HashMap<i32, usize> = HashMap::new();
    for num in nums {
        *freq.entry(num).or_insert(0) += 1;
    }

    let mut pairs: Vec<(i32, usize)> = freq.into_iter().collect();
    pairs.sort_by_key(|&(num, freq)| (freq, num));

    let top_three: Vec<i32> = pairs
        .into_iter()
        .take(3)
        .map(|(key, _)| key)
        .collect();

    let product: i32 = top_three.iter().product();

    product.to_string()
}
