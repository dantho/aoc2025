/// https://adventofcode.com/2025/day/2

pub fn run() {
    let _example = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";
    #[allow(unused_variables)]
    let input = include_str!("..\\input\\day2.txt");
    // let input = _example;
    let parsed_instructions: Vec<(u64, u64)> = input
        .lines()
        .take(1)
        .next()
        .unwrap()
        .split(',')
        .map(|s| {
            let mut n = s.split('-');
            (
                n.next().unwrap().parse::<u64>().unwrap(),
                n.next().unwrap().parse::<u64>().unwrap(),
            )
        })
        .collect::<Vec<_>>();

    // Display parsed instructions 
    println!(
        "Day 2 input contains {} ranges.  Here they are: \n{:?}",
        parsed_instructions.len(), parsed_instructions);

    // Part 1 - Count valid IDs in each range
    let mut part1_total_invalid_ids = 0u64;
    let mut part1_sum_of_invalid = 0u64;
    for (start, end) in &parsed_instructions {
        let mut range_invalid_ids = 0u64;
        let mut invalid_ids = Vec::new();
        for id in *start..=*end {
            if is_invalid_id(id) {
                range_invalid_ids += 1;
                part1_sum_of_invalid += id;
                invalid_ids.push(id);
            }
        }
        // println!("  Range {}-{} contains {} invalid IDs: {:?}", start, end, range_invalid_ids, invalid_ids);
        part1_total_invalid_ids += range_invalid_ids;
    }
    println!("Part 1: Total invalid IDs across all ranges = {}", part1_total_invalid_ids);
    println!("Part 1: Sum of all invalid IDs across all ranges = {}", part1_sum_of_invalid);
    assert!(part1_sum_of_invalid == 54641809925);
    
    // ***********************************
    // Unit Tests (will assert on failure)
    // ***********************************
    test_is_valid_id();
    test_factor();
}
// invalid IDs are any ID which is made only of some sequence of digits repeated twice.
fn is_invalid_id(id: u64) -> bool {
    let id_str = id.to_string();
    if id_str.len() % 2 != 0 {
        return false; // odd length IDs are always valid
    }
    id_str[..id_str.len() / 2] == id_str[id_str.len() / 2..]
}

fn factor(n: u64) -> Vec<u64> {
    let mut factors = Vec::new();
    let mut divisor = 2;
    let mut remainder = n;
    while remainder >= divisor * divisor {
        while remainder % divisor == 0 {
            factors.push(divisor);
            remainder /= divisor;
        }
        divisor += 1;
    }
    if remainder > 1 {
        factors.push(remainder);
    }
    factors
}

fn test_factor() {
    let test_cases: Vec<(u64, Vec<u64>)> = vec![
        (12, vec![2, 2, 3]),
        (28, vec![2, 2, 7]),
        (97, vec![97]),
        (100, vec![2, 2, 5, 5]),
        (360, vec![2, 2, 2, 3, 3, 5]),
    ];
    for (n, expected) in test_cases {
        let result = factor(n);
        assert_eq!(
            result, expected,
            "factor({}) returned {:?}, expected {:?}",
            n, result, expected
        );
    }
}   

fn test_is_valid_id() {
    let test_cases: Vec<(u64, bool)> = vec![
        (123456, false),
        (121212, false),
        (123123, true),
        (123124, false),
        (111222, false),
        (111111, true),
        (12341234, true),
        (12341235, false),
        (123123123, false),
        (123456123456, true),
        (999999999999, true),
        (999999999998, false),
    ];
    for (id, expected) in test_cases {
        let result = is_invalid_id(id);
        assert_eq!(
            result, expected,
            "is_invalid_id({}) returned {}, expected {}",
            id, result, expected
        );
    }
}
