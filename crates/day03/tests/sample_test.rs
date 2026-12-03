use day03::{part1, part2};

fn parse_sample(raw: &str) -> (&str, String) {
    let (input, expected_block) = raw
        .split_once("\n=== EXPECTED ===\n")
        .expect("sample should contain EXPECTED block");

    (input, expected_block.trim().to_string())
}

#[test]
fn sample1_passes() {
    let raw = include_str!("../sample1.txt");
    let (input, want) = parse_sample(raw);
    assert_eq!(part1(input), want);
}

#[test]
fn sample2_passes() {
    let raw = include_str!("../sample2.txt");
    let (input, want) = parse_sample(raw);
    assert_eq!(part2(input), want);
}

