use std::collections::HashSet;

use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2026/03.txt")]
fn invoke(input: &str) -> String {
    let mut trees: HashSet<(usize, usize)> = HashSet::new();
    for (i, line) in input.trim().lines().enumerate() {
        for (j, c) in line.chars().enumerate() {
            if c == '#' {
                trees.insert((i, j));
            }
        }
    }
    let max_i = trees.iter().max_by(|x, y| x.0.cmp(&y.0)).unwrap().0 + 1;
    // let max_j = trees.iter().max_by(|x, y| x.1.cmp(&y.1)).unwrap().1;

    let mut squares = 0;

    for tree in trees.iter() {
        let mut dists: HashSet<(isize, isize)> = HashSet::new();
        for t in trees.iter() {
            let i_dist: isize = t.0 as isize - tree.0 as isize;
            let j_dist: isize = t.1 as isize - tree.1 as isize;
            dists.insert((i_dist, j_dist));
        }
        for dist in 1..max_i {
            let dist = dist as isize;
            if dists.contains(&(dist, 0))
                && dists.contains(&(dist, dist))
                && dists.contains(&(0, dist))
            {
                squares += 1;
            }
        }
    }

    squares.to_string()
}

#[cfg(test)]
mod tests {
    use super::invoke;

    #[test]
    fn test() {
        let input = "#...#
.....
..#.#
.....
#.#.#";
        let result = invoke(input);
        assert_eq!(result, "2");

        let input = "#####
#####
#####
#####
#####";
        let result = invoke(input);
        assert_eq!(result, "30");
    }
}
