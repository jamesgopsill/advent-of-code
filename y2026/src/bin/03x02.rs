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
    let max_i = trees.iter().max_by(|x, y| x.0.cmp(&y.0)).unwrap().0;
    println!("{max_i:?}");

    let mut squares = 0;

    for tree in trees.iter() {
        let mut dists: HashSet<(isize, isize)> = HashSet::new();
        for t in trees.iter() {
            let i_dist: isize = t.0 as isize - tree.0 as isize;
            let j_dist: isize = t.1 as isize - tree.1 as isize;
            dists.insert((i_dist, j_dist));
        }
        for dist in 1..=max_i {
            let dist = dist as isize;
            for rot in 0..dist {
                // i is row, j is col
                let top_right = (rot, dist - rot);
                let bottom_right = (dist, dist - rot - rot);
                let bottom_left = (dist - rot, -rot);
                /*
                if tree.0 == 0 && tree.1 == 1 && dist == 4 {
                    println!("-> {dist} {top_right:?} {bottom_right:?} {bottom_left:?}");
                    println!("{dists:?}");
                }
                */
                if dists.contains(&top_right)
                    && dists.contains(&bottom_right)
                    && dists.contains(&bottom_left)
                {
                    squares += 1;
                }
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
.....
.....
#...#";
        let result = invoke(input);
        assert_eq!(result, "1");

        let input = ".#...
....#
.....
#....
...#.";
        let result = invoke(input);
        assert_eq!(result, "1");

        let input = "..#..
.....
#...#
.....
..#..";
        let result = invoke(input);
        assert_eq!(result, "1");

        let input = "....#..
.......
#......
.......
......#
.......
..#....";
        let result = invoke(input);
        assert_eq!(result, "1");

        let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        let result = invoke(input);
        assert_eq!(result, "6");

        let input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        let result = invoke(input);
        assert_eq!(result, "6");

        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        let result = invoke(input);
        assert_eq!(result, "5");

        let input = "#######
#######
#######
#######
#######
#######
#######";
        let result = invoke(input);
        assert_eq!(result, "196");
    }
}
