/// https://adventofcode.com/2025/day/2

pub fn run() {
    let _example = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";
    #[allow(unused_variables)]
    let input = include_str!("..\\input\\day2.txt");
    let input = _example;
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
    println!(
        "Day 2 input contains {} ranges.  Here they are: \n{:?}",
        parsed_instructions.len(),
        parsed_instructions
    );

    

    test_is_valid_id();
    test_factor();
}

fn is_valid_id(id: u64) -> bool {
    let id_str = id.to_string();
    for n_chars in (1..=id_str.len() / 2).rev() {
        let mut is_valid = false; // Assume invalid until proven otherwise (any mismatch makes it valid)
        if id_str.len() % n_chars != 0 {
            // Uneven lengths are always valid
            is_valid = true;
        } else {
            for n_repeat in 1..=(id_str.len() / n_chars) - 1 {
                if id_str[..n_chars] != id_str[n_chars * n_repeat..n_chars * (n_repeat + 1)] {
                    is_valid = true; // Any mismatch means this ID is valid for this n_chars size
                    break;
                }
            }
        }
        if !is_valid {
            return false;
        } // This is the ONLY way we can exit with a false -- we got through ALL n_repeat without a mismatch
    }
    return true;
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
        (123456, true),
        (121212, false),
        (123123, false),
        (123124, true),
        (111222, true),
        (111111, false),
        (12341234, false),
        (12341235, true),
        (123123123, false),
        (123456123456, false),
        (999999999999, false),
        (999999999998, true),
    ];
    for (id, expected) in test_cases {
        let result = is_valid_id(id);
        assert_eq!(
            result, expected,
            "is_valid_id({}) returned {}, expected {}",
            id, result, expected
        );
    }
}
