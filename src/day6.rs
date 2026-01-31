/// https://adventofcode.com/2025/day/6

pub fn run() {
    let input = include_str!("..\\input\\day6.txt");
    let _input = r#"123 328  51 64 
 45 64  387 23 
  6 98  215 314
*   +   *   +"#;
    let mut lines = input.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect::<Vec<_>>();
    let operator_line = lines.pop().unwrap(); // Grab/remove last item
    let operators = operator_line.split_whitespace().collect::<Vec<_>>();
    let params : Vec<Vec<i64>> = lines.iter()
        .map(|line| line.split_whitespace()
            .map(|num| num.parse::<i64>().unwrap())
            .collect())
        .collect();
    // Validate that all parameter lines have the same number of values
    for i in 1..params.len() {
        assert!(params[i].len() == params[0].len(), "All parameter lines must have the same number of values");
    }
    // Transpose rows and columns
    let params = (0..params[0].len()).map(|col_idx| {
        params.iter().map(|row| row[col_idx]).collect::<Vec<_>>()
    }).collect::<Vec<_>>();

    // Calculate sum or multiplication based on operators
    let results = params.iter().enumerate().map(|(i, row)| {
        let init = if operators[i] == "*" { 1 } else { 0 };
        row.iter().fold(init,|acc, &val| {
            match operators[i] {
                "*" => acc * val,
                "+" => acc + val,
                _ => panic!("Unsupported operator"),
            }
        })      
    }).collect::<Vec<_>>();
    println!("Sum of results: {}", results.iter().sum::<i64>());

    // Part 2 -- Reparse with whitespace preserved
    let mut lines = input.lines().collect::<Vec<_>>();
    let operator_line = lines.pop().unwrap(); // Grab/remove last item
    let mut operator_pos = operator_line.chars().enumerate().filter_map(|(i,c)|
        if !c.is_whitespace() {Some(i)} else {None}).collect::<Vec<_>>();
    operator_pos.push(lines[0].len()+1); // Mark end of the line for easier slicing. +1 _would be_ position index of next operator
    let slice_pos = operator_pos.iter().zip(operator_pos.iter().skip(1).map(|x| x-2)).map(|(start, end)| (*start, end)).collect::<Vec<_>>();
    println!("Slice positions: {:?}", slice_pos);

    // Slice
    let params : Vec<Vec<String>> = lines.iter()
        .map(|line| slice_pos.iter()
            .map(|(start, end)| line[*start..=*end].to_owned())
            .collect::<Vec<String>>())
        .collect();
    println!("Params: {:?}", params);

    // Transpose rows and columns
    let params = (0..params[0].len()).map(|col_idx| {
        params.iter().map(|row| row[col_idx].clone()).collect::<Vec<_>>()
    }).collect::<Vec<_>>();
    println!("Params: {:?}", params);

    // Now extract columnar values and compute Cephalopod numbers
    let params = params.iter().map(|column| {
        let column_width = column[0].len();
        (0..column_width).map(|char_idx| {
            let mut cephalopod_num = String::new();
            for part in column.iter() {
                let c = part.chars().nth(char_idx).unwrap();
                if !c.is_whitespace() {
                    cephalopod_num.push(c);
                }
            }
            cephalopod_num.parse::<i64>().unwrap()
        }).collect::<Vec<i64>>()
    }).collect::<Vec<Vec<i64>>>();
    println!("Params: {:?}", params);

    // Calculate sum or multiplication based on operators
    let results = params.iter().enumerate().map(|(i, row)| {
        let init = if operators[i] == "*" { 1 } else { 0 };
        row.iter().fold(init,|acc, &val| {
            match operators[i] {
                "*" => acc * val,
                "+" => acc + val,
                _ => panic!("Unsupported operator"),
            }
        })      
    }).collect::<Vec<_>>();
    println!("Sum of results: {}", results.iter().sum::<i64>());
}

