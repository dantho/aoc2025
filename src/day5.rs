/// https://adventofcode.com/2025/day/5

pub fn run() {
    let input = r#"3-5
                   10-14
                   16-20
                   12-18

                   1
                   5
                   8
                   11
                   17
                   32"#;
    let _input = include_str!("..\\input\\day5.txt");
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
}
