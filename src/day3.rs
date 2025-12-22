/// https://adventofcode.com/2025/day/3
pub fn run() {
    let _input = r#"
        987654321111111
        811111111111119
        234234234234278
        818181911112111
        "#;
    let input = include_str!("..\\input\\day3.txt");
    let parsed_battery_banks: Vec<_> = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    println!("Day 3 contains {} battery banks", parsed_battery_banks.len());

    let max_joltage_per_bank: Vec<_> = parsed_battery_banks
        .iter()
        .map(|&bank| find_first_and_second_digit(bank))
        .map(|(first, second)| {
            let first_digit = first.to_digit(10).unwrap();
            let second_digit = second.to_digit(10).unwrap();
            first_digit * 10 + second_digit
        })
        .collect();

    // Part 1: Sum of max 2-digit joltage from each battery bank
    let total_joltage: u32 = max_joltage_per_bank.iter().sum();
    println!("Total Part 1 joltage from all battery banks: {}", total_joltage);

    // Part 2: Find the 12-digit joltage from each battery bank
    let joltage_12_digits: Vec<u64> = parsed_battery_banks
        .iter()
        .map(|&bank| find_12_digits(bank).iter().fold(0, |acc, &digit| acc * 10 + digit.to_digit(10).unwrap() as u64))
        .collect();
    let total_joltage_12: u64 = joltage_12_digits.iter().sum();
    println!("Total Part 2 joltage from all battery banks: {}", total_joltage_12);

    // **********************
    // Unit tests
    // **********************
    test_find_two_digits();
    test_find_12_digits();
}

fn find_first_and_second_digit(bank: &str) -> (char, char) {
    let (first, first_ndx) = find_largest_digit(bank[..bank.len() - 1].as_ref());
    let (second, _) = find_largest_digit(bank[first_ndx + 1..].as_ref());
    (first, second)
}

fn find_12_digits(bank: &str) -> Vec<char> {
    let mut twelve = Vec::new();
    let mut right_side = bank;
    for digit_num in (1..=12).rev() {
        let (digit, found_pos) = find_largest_digit(right_side[..right_side.len() - (digit_num-1)].as_ref());
        twelve.push(digit);
        right_side = &right_side[found_pos + 1..];
    }
    twelve
}

fn find_largest_digit(bank: &str) -> (char, usize) {
    for digit in ('0'..='9').rev() {
        let found_at = bank.chars().enumerate().find(|&(_, c)| c == digit);
        if let Some((idx, _)) = found_at {
            return (digit, idx);
        }
    }
    panic!("No digit found in input");
}
fn test_find_12_digits() {
    let test_cases = vec![
        ("987654321111111", vec!['9', '8', '7', '6', '5', '4', '3', '2', '1', '1', '1', '1']),
        ("811111111111119", vec!['8', '1', '1', '1', '1', '1', '1', '1', '1', '1', '1', '9']),
        ("234234234234278", vec!['4', '3', '4', '2', '3', '4', '2', '3', '4', '2', '7', '8']),
        ("818181911112111", vec!['8', '8', '8', '9', '1', '1', '1', '1', '2', '1', '1', '1']),
    ];

    for (input, expected) in test_cases {
        let result = find_12_digits(input);
        assert_eq!(expected, result, "Failed for input: {}", input);
    }

    println!("All test cases for find_12_digits passed!");
}   
fn test_find_two_digits() {
    let test_cases = vec![
        ("987654321111111", ('9', '8')),
        ("811111111111119", ('8', '9')),
        ("234234234234278", ('7', '8')),
        ("818181911112111", ('9', '2')),
        ("1234567890", ('9', '0')),
        ("0000000000", ('0', '0')),
        ("5555555555", ('5', '5')),
    ];

    for (input, expected) in test_cases {
        let result = find_first_and_second_digit(input);
        assert_eq!(expected, result, "Failed for input: {}", input);
    }

    println!("All test cases passed!");
}
