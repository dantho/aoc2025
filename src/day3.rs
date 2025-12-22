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

    let total_joltage: u32 = max_joltage_per_bank.iter().sum();
    println!("Total joltage from all battery banks: {}", total_joltage);

    // **********************
    // Unit tests
    // **********************
    test_find_two_digits();
}

fn find_first_and_second_digit(bank: &str) -> (char, char) {
    let (first, first_ndx) = find_largest_digit(bank[..bank.len() - 1].as_ref());
    let (second, _) = find_largest_digit(bank[first_ndx + 1..].as_ref());
    (first, second)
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
