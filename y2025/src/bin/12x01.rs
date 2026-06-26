use std::collections::HashSet;
use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2025/12.txt")]
fn invoke(input: &str) -> String {
    let lines = input.lines();

    // Handle presents first
    let mut i = 0;
    let mut locs: Vec<(i32, i32)> = Vec::new();
    let mut presents: Vec<Present> = Vec::new();
    let mut trees: Vec<&str> = Vec::new();
    for line in lines {
        if line.contains("x") {
            trees.push(line);
            continue;
        }
        if line.contains(":") {
            i = 0;
            locs.clear();
            continue;
        }
        if line.is_empty() {
            let present = Present::new(locs.clone());
            presents.push(present);
            i = 0;
            locs.clear();
            continue;
        }
        for (j, c) in line.chars().enumerate() {
            if c == '#' {
                locs.push((i, j as i32));
            }
        }
        i += 1;
    }

    println!("{presents:?}");
    println!("{trees:?}");

    let packable_trees = 0;
    for tree in trees {
        let (left, right) = tree.split_once(":").expect("Should be a colon");
        let (x, y) = left.split_once("x").expect("Should have dims");
        let x: i32 = x.parse().expect("Should be a number.");
        let y: i32 = y.parse().expect("Should be a number");

        let required: Vec<u32> = right
            .split_whitespace()
            .map(|v| v.parse::<u32>().expect("Should parse"))
            .collect();

        let mut presents_positions: Vec<Vec<Vec<(i32, i32)>>> = Vec::new();
        for (i, r) in required.iter().enumerate() {
            for _ in 0..*r {
                let p = &presents[i];
                presents_positions.push(p.positions(x, y));
            }
        }
        println!("Presents to fit: {}", presents_positions.len());

        let mut psets: Vec<HashSet<(i32, i32)>> = vec![HashSet::new()];
        let mut n = 0;
        while let Some(present_positions) = presents_positions.pop() {
            let mut new_psets: Vec<HashSet<(i32, i32)>> = Vec::new();
            for pset in psets.iter() {
                for locs in present_positions.iter() {
                    let mut overlaps = false;
                    for loc in locs.iter() {
                        if pset.contains(loc) {
                            overlaps = true;
                            break;
                        }
                    }
                    println!("Overlaps: {}", overlaps);
                    if !overlaps {
                        let mut new_set = pset.clone();
                        for loc in locs {
                            new_set.insert(*loc);
                        }
                        new_psets.push(new_set);
                    }
                }
            }
            n += 1;
            println!("{} Arrangements {}", n, new_psets.len());
            psets = new_psets;
        }
        println!("Arrangements: {}", psets.len());
    }
    todo!()
}

#[derive(Debug)]
struct Present {
    locs: Vec<(i32, i32)>,
}

impl Present {
    fn new(locs: Vec<(i32, i32)>) -> Self {
        Self { locs }
    }

    fn positions(&self, x: i32, y: i32) -> Vec<Vec<(i32, i32)>> {
        let mut possible: Vec<Vec<(i32, i32)>> = Vec::new();
        for i in 0..x {
            for j in 0..y {
                let mut pos: Vec<(i32, i32)> = Vec::new();
                for loc in self.locs.iter() {
                    pos.push((loc.0 + i, loc.1 + j));
                }
                // check bounds
                let mut out_of_bounds = false;
                for p in pos.iter() {
                    if p.0 > x || p.1 > y {
                        out_of_bounds = true;
                    }
                }
                if !out_of_bounds {
                    println!("Adding possible location");
                    possible.push(pos);
                }
            }
        }
        possible
    }
}

#[cfg(test)]
mod tests {
    use super::invoke;

    #[test]
    fn test_a() {
        let input = "0:
###
##.
##.

1:
###
##.
.##

2:
.##
###
##.

3:
##.
###
##.

4:
###
#..
###

5:
###
.#.
###

4x4: 0 0 0 0 2 0
12x5: 1 0 1 0 2 2
12x5: 1 0 1 0 3 2
";
        let result = invoke(input);
        assert_eq!(result, "2");
    }
}
