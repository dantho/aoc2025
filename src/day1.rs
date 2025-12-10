pub fn run() {
    let _instructions = r#"
        L68
        L30
        R48
        L5
        R60
        L55
        L1
        L99
        R14
        L82
        "#;
    let instructions =  include_str!("..\\input\\day1.txt");
    let parsed_instructions: Vec<_> = instructions
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (turn, distance) = line.split_at(1);
            let distance: i32 = distance.parse().unwrap();
            (turn, distance)
        })
        .collect();
    let mut zero_count_part1 = 0;
    let mut zero_count_part2 = 0;
    let final_position =
        parsed_instructions.iter().fold(50, |position, &(turn, distance)| {
            // println!("Part2 Zero count is {} at {} moving {}{}", zero_count_part2, position, turn, distance);
            let new_position =
                if turn == "R" {
                    zero_count_part2 += (position + distance) / 100;
                    position + distance
                } else {
                    if distance >= position {
                        zero_count_part2 += (distance-position) / 100 + if position == 0 {0} else {1};
                    }
                    position - distance
                };
            if new_position % 100 == 0 {
                zero_count_part1+=1;
            }
            (new_position % 100 + 100) % 100 // ensure positive modulo
        });
    // if part_num == 2 {
    //     assert!(zero_count > 4844,"{} is too low", zero_count);
    //     assert!(zero_count < 6677, "{} is too high", zero_count);
    //     assert!(zero_count != 6499, "{} is incorrect", zero_count);
    // }
    // println!("Part2 Zero count is {} at {} (final)", zero_count_part2, final_position);
    println!("Final position: {}", final_position);
    println!("Part1 Zero crossings: {}", zero_count_part1);
    println!("Part2 Zero crossings: {}", zero_count_part2);
}
