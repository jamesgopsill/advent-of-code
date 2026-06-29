use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2020/05.txt")]
fn invoke(input: &str) -> String {
    let mut highest = 0;
    for line in input.lines() {
        let pass = BoardingPass(line);
        let id = pass.id();
        if id > highest {
            highest = id
        }
    }
    highest.to_string()
}

struct BoardingPass<'a>(&'a str);

impl<'a> BoardingPass<'a> {
    fn partition(&self) -> (u32, u32) {
        let mut left_row = 0;
        let mut right_row = 127;
        let mut left_col = 0;
        let mut right_col = 7;

        for c in self.0.chars() {
            match c {
                'F' => {
                    let mid = ((right_row - left_row) / 2) + left_row;
                    right_row = mid;
                }
                'B' => {
                    let mid = ((right_row - left_row) / 2) + left_row;
                    left_row = mid;
                }
                'L' => {
                    let mid = ((right_col - left_col) / 2) + left_col;
                    right_col = mid;
                }
                'R' => {
                    let mid = ((right_col - left_col) / 2) + left_col;
                    left_col = mid;
                }
                _ => unreachable!(),
            }
        }

        (right_row, right_col)
    }

    fn id(&self) -> u32 {
        let (row, col) = self.partition();
        row * 8 + col
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_a() {
        let input = "FBFBBFFRLR";
        let pass = BoardingPass(input);
        let (row, col) = pass.partition();
        assert_eq!(row, 44);
        assert_eq!(col, 5);
    }

    #[test]
    fn test_b() {
        let input = "FBFBBFBRLL";
        let pass = BoardingPass(input);
        let (row, col) = pass.partition();
        assert_eq!(row, 45);
        assert_eq!(col, 4);
    }

    #[test]
    fn test_c() {
        let input = "BFFFBBFRRR";
        let pass = BoardingPass(input);
        let (row, col) = pass.partition();
        assert_eq!(row, 70);
        assert_eq!(col, 7);
        let id = pass.id();
        assert_eq!(id, 567);
    }

    #[test]
    fn test_d() {
        let input = "FFFBBBFRRR";
        let pass = BoardingPass(input);
        let (row, col) = pass.partition();
        assert_eq!(row, 14);
        assert_eq!(col, 7);
        let id = pass.id();
        assert_eq!(id, 119);
    }

    #[test]
    fn test_e() {
        let input = "BBFFBBFRLL";
        let pass = BoardingPass(input);
        let (row, col) = pass.partition();
        assert_eq!(row, 102);
        assert_eq!(col, 4);
        let id = pass.id();
        assert_eq!(id, 820);
    }
}
