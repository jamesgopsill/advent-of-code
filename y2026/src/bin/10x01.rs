use std::collections::{HashMap, HashSet};

use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2026/10.txt")]
fn invoke(input: &str) -> String {
    let regions = input.split("\n\n");
    let mut ans: u64 = 1;
    for region in regions {
        ans *= evaluate_region(region)
    }
    ans.to_string()
}

type Position = (usize, usize);

fn evaluate_region(input: &str) -> u64 {
    let map: Vec<Vec<char>> = input.trim().lines().map(|l| l.chars().collect()).collect();
    let mut graph: HashMap<Position, Vec<Position>> = HashMap::new();
    let mut robots: Vec<Position> = Vec::new();
    let mut shelters: Vec<Position> = Vec::new();

    for row in 1..map.len() - 1 {
        for col in 1..map[0].len() - 1 {
            if map[row][col] != '#' {
                let node: Position = (row, col);
                let mut neighbours: Vec<Position> = Vec::new();
                if map[row - 1][col] != '#' {
                    neighbours.push((row - 1, col))
                }
                if map[row + 1][col] != '#' {
                    neighbours.push((row + 1, col))
                }
                if map[row][col - 1] != '#' {
                    neighbours.push((row, col - 1))
                }
                if map[row][col + 1] != '#' {
                    neighbours.push((row, col + 1))
                }
                graph.insert(node, neighbours);
                if map[row][col] == '@' {
                    robots.push((row, col));
                }
                if map[row][col] == 'S' {
                    shelters.push((row, col))
                }
            }
        }
    }

    println!("Robots: {robots:?}");
    println!("Shelters: {shelters:?}");

    let mut sum: u64 = 0;
    for robot in robots {
        let mut next: Vec<Position> = Vec::new();
        let mut visited: HashSet<Position> = HashSet::new();
        visited.insert(robot);
        let neighbours = graph.get(&robot).unwrap();
        next.extend(neighbours);
        let mut travelled: u64 = 0;
        let mut flag = false;
        while !flag {
            travelled += 1;
            let mut next_next: Vec<Position> = Vec::new();
            for n in next.iter() {
                visited.insert(*n);
                if map[n.0][n.1] == 'S' {
                    flag = true;
                    break;
                } else {
                    let neighbours = graph.get(n).unwrap();
                    for ne in neighbours {
                        if !visited.contains(ne) && !next_next.contains(ne) {
                            next_next.push(*ne);
                        }
                    }
                }
            }
            next = next_next;
        }

        println!("Instructions: {}", travelled);
        sum += travelled;
    }

    sum
}

#[cfg(test)]
mod tests {
    use crate::{evaluate_region, invoke};

    #[test]
    fn test_a() {
        let input = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";
        let result = evaluate_region(input);
        assert_eq!(result, 28);
    }

    #[test]
    fn test_b() {
        let input = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
        let result = invoke(input);
        assert_eq!(result, "48384");
    }
}
