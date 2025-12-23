use core::num;

/// https://adventofcode.com/2025/day/4
pub fn run() {
    let _input = r#"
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
    let input = include_str!("..\\input\\day4.txt");
    let rolls_of_paper: Vec<_> = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    println!("Day 4 map contains {} rows and {} columns", rolls_of_paper.len(), rolls_of_paper[0].len());


    // Part 1:
    // Translate character map into numeric map, where 1 is for '@' and 0 for '.'
    // Also add two blank rows and columns at the left and top of the map to avoid boundary checks later
    let mut numeric_map = vec![vec![0u8; rolls_of_paper[0].len()+2]; rolls_of_paper.len()+2];
    for (y, row) in rolls_of_paper.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            numeric_map[y+1][x+1] = if ch == '@' { 1 } else { 0 };
        }
    }
    let mut numeric_map2 = numeric_map.clone();
    let mut total_rolls_removed = 0;
    loop {
        // Now create a summation map adding 3x3 blocks
        let summation_map = numeric_map.iter().zip(numeric_map.iter().skip(1)).zip(numeric_map.iter().skip(2))
            .map(|((row1, row2), row3)| {
                row1.iter().zip(row2.iter()).zip(row3.iter())
                    .map(|((a, b), c)| a + b + c)
                    .collect::<Vec<u8>>()
                })
        //     .collect::<Vec<Vec<u8>>>();
        // let summation_map = summation_map.iter()
            .map(|row| {
                row.iter().zip(row.iter().skip(1)).zip(row.iter().skip(2))
                    .map(|((a, b), c)| a + b + c)
                    .collect::<Vec<u8>>()
                })
            .collect::<Vec<Vec<u8>>>();
        // println!("Numeric map:");
        // for row in &numeric_map {
        //     println!("{:?}", row);
        // }
        // println!("Summation map:");
        // for row in &summation_map {
        //     println!("{:?}", row);
        // }

        // Now find the positions in the summation map that have a value below 5 *and* have a center cell of 1 in the numeric map
        // Note instructions say "less than 4" neighbors, but we're counting "self", so it becomes "less than 5" total
        let rolls_removed = summation_map.iter().enumerate().map(|(y, row)| {
            row.iter().enumerate().filter(|&(x, &val)| {
                let remove = val < 5 && numeric_map[y+1][x+1] == 1;
                if remove {
                    numeric_map2[y+1][x+1] = 0; // Remove the roll IN THE COPY MAP
                }
                remove
            }).count()
        }).sum::<usize>();

        // Loop termination condition -- stop when no changes occur (no more rolls removed)
        if rolls_removed == 0  {
            break;
        }
        if total_rolls_removed == 0 {
            println!("Part 1: Rolls of paper removed: {}", rolls_removed);
        }   
        total_rolls_removed += rolls_removed;
        println!("Removed {} rolls in this iteration, total removed so far: {}", rolls_removed, total_rolls_removed);
        numeric_map = numeric_map2.clone();
    }
    println!("Part 2: Rolls of paper removed via iteration: {}", total_rolls_removed);
}
