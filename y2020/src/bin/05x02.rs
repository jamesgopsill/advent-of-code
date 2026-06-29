use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2020/05.txt")]
fn invoke(input: &str) -> String {
    let mut ids: Vec<u32> = Vec::new();
    for line in input.lines() {
        let pass = BoardingPass(line);
        ids.push(pass.id())
    }
    ids.sort();
    for win in ids.windows(2) {
        if win[1] - win[0] == 2 {
            return (win[0] + 1).to_string();
        }
    }
    unreachable!()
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
