/// https://adventofcode.com/2025/day/4
pub fn run() {
    let input = r#"
        ..@@.@@@@.
        @@@.@.@.@@
        @@@@@.@.@@
        @.@@@@..@.
        @@.@@@@.@@
        .@@@@@@@.@
        .@.@.@.@@@
        @.@@@.@@@@
        .@@@@@@@@.
        @.@.@@@.@.
        "#;
    let _input = include_str!("..\\input\\day4.txt");
    let rolls_of_paper: Vec<_> = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    println!("Day 4 map contains {} rows and {} columns", rolls_of_paper.len(), rolls_of_paper[0].len());


    // Part 1:


    // **********************
    // Unit tests
    // **********************
}