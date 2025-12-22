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
    let mut total_invalid_ids_part1 = 0u64;
    let mut total_invalid_ids_part2 = 0u64;
    let mut sum_of_invalid_part1 = 0u64;
    let mut sum_of_invalid_part2 = 0u64;
    for (start, end) in &parsed_instructions {
        let mut range_invalid_ids_part1 = 0u64;
        let mut range_invalid_ids_part2 = 0u64;
        for id in *start..=*end {
            if is_invalid_id_part1(id) {
                range_invalid_ids_part1 += 1;
                sum_of_invalid_part1 += id;
            }
            if is_invalid_id_part2(id) {
                range_invalid_ids_part2 += 1;
                sum_of_invalid_part2 += id;
            }
        }
        // println!("  Range {}-{} contains {} invalid IDs: {:?}", start, end, range_invalid_ids, invalid_ids);
        total_invalid_ids_part1 += range_invalid_ids_part1;
        total_invalid_ids_part2 += range_invalid_ids_part2;
    }
    println!("Part 1: Total invalid IDs across all ranges = {}", total_invalid_ids_part1);
    println!("Part 1: Sum of all invalid IDs across all ranges = {}", sum_of_invalid_part1);
    assert!(sum_of_invalid_part1 == 54641809925);
    println!("Part 2: Total invalid IDs across all ranges = {}", total_invalid_ids_part2);
    println!("Part 2: Sum of all invalid IDs across all ranges = {}", sum_of_invalid_part2);
    assert!(sum_of_invalid_part1 == 0); // --- IGNORE ---
    
    // ***********************************
    // Unit Tests (will assert on failure)
    // ***********************************
    test_is_invalid_id_part1();
    test_is_invalid_id_part2();
    test_factor();
}

// invalid IDs are any ID which is made only of some sequence of digits repeated twice.
fn is_invalid_id_part1(id: u64) -> bool {
    let id_str = id.to_string();
    if id_str.len() % 2 != 0 {
        return false; // odd length IDs are always valid
    }
    id_str[..id_str.len() / 2] == id_str[id_str.len() / 2..]
}

fn is_invalid_id_part2(id: u64) -> bool {
    let id_str = id.to_string();
    for match_len in 1..=(id_str.len() / 2) {
        if id_str.len() % match_len != 0 {
            continue; // skip lengths that don't divide evenly
        }
        let mut is_invalid = true; // assume it's invalid until proven otherwise
        for i in (match_len..id_str.len()).step_by(match_len) {
            if id_str[i..i + match_len] != id_str[0..match_len] {
                is_invalid = false;
                break;
            }
        }
        if is_invalid {
            return true; // found a repeating pattern
        }
    }
    return false; // no repeating patterns found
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

fn test_is_invalid_id_part1() {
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
        let result = is_invalid_id_part1(id);
        assert_eq!(
            result, expected,
            "is_invalid_id_part1({}) returned {}, expected {}",
            id, result, expected
        );
    }
}

fn test_is_invalid_id_part2() {
    let test_cases: Vec<(u64, bool)> = vec![
        (12341234, true),
        (123123123, true),
        (1212121212, true),
        (1111111, true),
        (123456123456, true),
        (999999999999, true),
        (999999999998, false),
    ];
    for (id, expected) in test_cases {
        let result = is_invalid_id_part2(id);
        assert_eq!(
            result, expected,
            "is_invalid_id_part2({}) returned {}, expected {}",
            id, result, expected
        );
    }
}
