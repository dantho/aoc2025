/// https://adventofcode.com/2025/day/5

pub fn run() {
    let _input = r#"3-5
                   10-14
                   16-20
                   12-18

                   1
                   5
                   8
                   11
                   17
                   32"#;
    let input = include_str!("..\\input\\day5.txt");
    let fresh_ranges: Vec<_> = input
        .lines()
        .map(str::trim)
        .take_while(|line|!line.trim().is_empty())
        .map(|range_str| {
            let mut lhs_rhs =range_str.split("-");
            let lhs = lhs_rhs.next().unwrap().parse::<u64>().unwrap();
            let rhs = lhs_rhs.next().unwrap().parse::<u64>().unwrap();
            (lhs, rhs)
        })
        .collect();
    let available_ids: Vec<_> = input
        .lines()
        .map(str::trim)
        .skip_while(|line|!line.trim().is_empty())
        .filter(|line|!line.trim().is_empty())
        .map(|id_str|id_str.parse::<u64>().unwrap())
        .collect();
    println!("Day 5 database contains {} ranges and {} available IDs", fresh_ranges.len(), available_ids.len());

    // Part 1:
    let fresh_count = available_ids.iter().filter(|id| {
        fresh_ranges.iter().any(|(lhs, rhs)| **id >= *lhs && **id <= *rhs)
    }).count();

    println!("Part 1: There are {} available IDs that are fresh", fresh_count);

    // Part 2:
    // create a sorted set of fresh_ranges, sorted by the lhs value
    let mut fresh_ranges = fresh_ranges;
    fresh_ranges.sort_by_key(|(lhs, _rhs)| *lhs);
    // Create a new set of ranges that merge overlapping ranges into a single range
    let mut merged_ranges: Vec<Option<(u64, u64)>> = fresh_ranges.iter().map(|r| Some(*r)).collect();
    for i in 0..merged_ranges.len() {
        match merged_ranges[i] {
            None => continue,
            Some(_) => {},
        }
        let (mut lhs, mut rhs) = merged_ranges[i].unwrap();
        for j in i+1..merged_ranges.len() {
            match merged_ranges[j] {
                Some((other_lhs, other_rhs)) => {
                    if !(rhs < other_lhs || lhs > other_rhs) {
                        lhs = lhs.min(other_lhs);
                        rhs = rhs.max(other_rhs);
                        merged_ranges[j] = None;
                    }
                },
                None => {},
            }
        }
        merged_ranges[i] = Some((lhs, rhs));
    }
    let merged_ranges: Vec<(u64, u64)> = merged_ranges.into_iter().filter_map(|r| r).collect();
    // Count all possible IDs in merged ranges, inclusive
    let total_fresh_ids: u64 = merged_ranges.iter().map(|(lhs, rhs)| rhs - lhs + 1).sum();

    println!("Merged ranges: {:?}", merged_ranges);
    println!("Part 2: There are {} total fresh IDs in the database", total_fresh_ids);
}