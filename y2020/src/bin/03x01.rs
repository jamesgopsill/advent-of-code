use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2020/03.txt")]
fn invoke(input: &str) -> String {
    let map: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
    let max_x = map[0].len();
    let max_y = map.len();

    let mut pos = Position { x: 0, y: 0 };
    let mut trees = 0;
    while pos.y < max_y - 1 {
        // Move
        pos.x += 3;
        // Wrap (if needed)
        if pos.x >= max_x {
            pos.x -= max_x;
        }
        pos.y += 1;
        // Check
        if map[pos.y][pos.x] == '#' {
            trees += 1;
        }
    }

    trees.to_string()
}

struct Position {
    x: usize,
    y: usize,
}

#[cfg(test)]
mod tests {
    use super::invoke;

    #[test]
    fn test_a() {
        let input = "..##.......
#...#...#..
.#....#..#.
..#.#...#.#
.#...##..#.
..#.##.....
.#.#.#....#
.#........#
#.##...#...
#...##....#
.#..#...#.#";
        let result = invoke(input);
        assert_eq!(result, "7");
    }
}
