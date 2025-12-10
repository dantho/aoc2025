pub fn run() {
    let _example = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";
    #[allow(unused_variables)]
    let input =  include_str!("..\\input\\day2.txt");
    let input = _example;
    let parsed_instructions: Vec<(u64,u64)> = input.lines().take(1).next().unwrap().split(',').map(|s| {let mut n = s.split('-'); (n.next().unwrap().parse::<u64>().unwrap(), n.next().unwrap().parse::<u64>().unwrap())}).collect::<Vec<_>>();
    println!("Day 2 input contains {} ranges.  Here they are: \n{:?}", parsed_instructions.len(), parsed_instructions);
}
