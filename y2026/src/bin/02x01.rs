use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2026/02.txt")]
fn invoke(input: &str) -> String {
    let mut robot = Robot::default();
    for c in input.trim().chars() {
        robot.walk(c);
    }
    robot.travelled.to_string()
}

pub struct Robot {
    travelled: usize,
    loc: [char; 6],
}

impl Default for Robot {
    fn default() -> Self {
        Self {
            travelled: 0,
            loc: ['r', 'o', 'y', 'g', 'b', 'v'],
        }
    }
}

impl Robot {
    fn walk(&mut self, c: char) {
        let index = self.loc.iter().position(|&v| v == c);
        match index {
            Some(idx) => {
                if idx == 0 {
                    self.travelled += self.loc.len();
                } else {
                    self.travelled += idx;
                    self.loc.rotate_left(idx);
                }
            }
            None => panic!("Should not get here."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::invoke;

    #[test]
    fn test() {
        let input = "roygbv";
        let result = invoke(input);
        assert_eq!(result, "11");
        let input = "vbgyor";
        let result = invoke(input);
        assert_eq!(result, "30");
        let input = "vvvvvv";
        let result = invoke(input);
        assert_eq!(result, "35");
    }
}
