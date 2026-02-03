use std::str::SplitTerminator;

/// https://adventofcode.com/2025/day/7

pub fn run() {
    let input = include_str!("..\\input\\day7.txt");
    let _input = r#"
.......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
..............."#;
    println!("Lines: {}", input);

    let mut grid = input.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).map(|l| l.chars().collect::<Vec<char>>()).collect::<Vec<_>>();
    let starting_pos = grid.iter().enumerate().take(1).find_map(|(y, l)| {
        l.iter().position(|&c| c == 'S').map(|x| (x, y))
    }).unwrap();
    println!("Starting position: {:?}", starting_pos);

    assert!(grid[starting_pos.1][starting_pos.0] == 'S');
    assert!(grid[starting_pos.1+1][starting_pos.0] == '.');
    
    let mut paths = vec![];
    paths.push(starting_pos);
    let all_but_last_row = grid.len() - 2;
    for _ in 0..all_but_last_row {
        let mut next_paths = vec![];
        paths.into_iter().for_each(|(x, y)| {
            if grid[y+1][x] == '^' {
                if grid[y+1][x-1] == '.' {
                    grid[y+1][x-1] = '|'; // Mark path
                    next_paths.push((x-1, y+1)); // Continue down left
                }
                if grid[y+1][x+1] == '.' {
                    grid[y+1][x+1] = '|'; // Mark path
                    next_paths.push((x+1, y+1)); // Continue down right
                }
            } else if grid[y+1][x] == '.' {
                grid[y+1][x] = '|'; // Mark path
                next_paths.push((x, y+1)); // Continue down
            } else if grid[y+1][x] == '|' {
            } else {
                panic!("Unexpected character at ({}, {}): {}", x, y+1, grid[y+1][x]);
            }
        });
        paths = next_paths;
    }
    let splitter_pos : Vec<(usize, usize)> = 
    (0..grid.len()).flat_map(|y| {
        (0..grid[0].len()).filter_map(|x| {
            if grid[y][x] == '^' {
                Some((x, y))
            }
            else {
                None
            }
        }).collect::<Vec<_>>()
    }).filter(|(x,y)| grid[y-1][*x] == '|') // Count only splitters that have tachyon beams leading into them
    .collect();

    println!("Final grid:");
    for line in &grid {
        let line_str: String = line.iter().collect();
        println!("{}", line_str);
    }

    println!("Part 1: There are {} Splitters.", splitter_pos.len());

    // Part 2:
    // Aggregate Tachyon beam path-count from left to right, then top to bottom.
    // Path counts from beams directly above,
    // or from beams above splitters on left or right.

    let mut path_counts: Vec<Vec<u64>> = vec![vec![0; grid[0].len()]; grid.len()];
    path_counts[starting_pos.1][starting_pos.0] = 1;
    for y in starting_pos.1+1..grid.len()-1 {
        for x in 0..grid[0].len() {
            if grid[y][x] == '.' || grid[y][x] == '^' {
                continue;
            } else if grid[y][x] == '|' {
                path_counts[y][x] += path_counts[y-1][x];
                if x>0 && grid[y][x-1] == '^' {
                    path_counts[y][x] += path_counts[y-1][x-1];
                }
                if x+1 < grid[0].len() && grid[y][x+1] == '^' {
                    path_counts[y][x] += path_counts[y-1][x+1];
                }
            } else {
                panic!("Unexpected character at ({}, {}): {}", x, y+1, grid[y+1][x]);
            }
        }
    }
    let total_paths_to_bottom: u64 = path_counts[grid.len()-2].iter().sum();
    println!("Part 2: There are {} total paths to the bottom.", total_paths_to_bottom);

}
