/// https://adventofcode.com/2025/day/8

pub fn run() {
    let input = include_str!("..\\input\\day8.txt");
    let _input = r#"
162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689
"#;
    let points : Vec<(u64, u64, u64)> = input.lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(|l| l.split(',')
            .map(|num_str| num_str.parse::<u64>().unwrap()))
            .map(|mut nums| {
                let x = nums.next().unwrap();
                let y = nums.next().unwrap();
                let z = nums.next().unwrap();
                (x, y, z)
        }).collect();

    let input_is_example = points.len() <= 20;
    if input_is_example {
        println!("Points: {:?}", points);
    }

    // Distance squared matrix
    let mut dist = vec![vec![u64::MAX; points.len()]; points.len()];   

    for (i, &(x1, y1, z1)) in points.iter().enumerate() {
        for (j, &(x2, y2, z2)) in points.iter().enumerate().take(i) {
            let dx = if x1 > x2 { x1 - x2 } else { x2 - x1 };
            let dy = if y1 > y2 { y1 - y2 } else { y2 - y1 };
            let dz = if z1 > z2 { z1 - z2 } else { z2 - z1 };
            let d2 = dx*dx + dy*dy + dz*dz;
            dist[i][j] = d2;
        }
    }

    let mut sorted_distances: Vec<(u64, (usize, usize))> = dist.into_iter()
        .enumerate()
        .flat_map(|(i, row)| {
            row.into_iter().enumerate().filter_map(move |(j, d2)| {
                if d2 != u64::MAX {
                    Some((d2 as u64, (i, j)))
                } else {
                    None
                }
            })
        })
        .collect();
    // Sort by distance squared, smallest first
    sorted_distances.sort_by_key(|&(d2, _)| d2);

    let closest_pair_cnt = if input_is_example { 10 } else { 1000 };
    let closest_pairs: Vec<(u64, (usize, usize))> = sorted_distances.into_iter()
        .take(closest_pair_cnt).collect();

    if input_is_example {
        println!("closest pairs: {:?}", closest_pairs);
    }

    // To find circuits among closest pairs, we focus ONLY on the pairs themselves.
    let mut closest_pairs: Vec<(usize, usize)> = closest_pairs.into_iter()
        .map(|(_, (i, j))| {
            if i < j { (i, j) } else { (j, i) }
        }).collect();
    // Sort by first index, then second index (makes circuit detection easier)
    closest_pairs.sort_by_key(|&(i, j)| (i, j));

    // Detect circuits by grouping connected indices
    let mut circuits: Vec<Vec<usize>> = vec![];
    for &(i, j) in &closest_pairs {
        let mut found = false;
        for circuit in &mut circuits {
            if circuit.contains(&i) || circuit.contains(&j) {
                if !circuit.contains(&i) {
                    circuit.push(i);
                }
                if !circuit.contains(&j) {
                    circuit.push(j);
                }
                found = true;
                break;
            }
        }
        if !found {
            circuits.push(vec![i, j]);
        }
        if input_is_example {
            println!("Circuits: {:?}", circuits);
        }
    }

    // Find circuit sizes
    let mut circuit_sizes: Vec<usize> = circuits.iter().map(|c| c.len()).collect();
    circuit_sizes.sort(); // smallest first, we'll user reverse below
    let part1 = circuit_sizes.iter().rev().take(3).product::<usize>();
    println!("Part 1: {}", part1);
    assert!(part1 > 5625);
    // Part 2:

}
