use std::collections::HashMap;

use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2026/02.txt")]
fn invoke(input: &str) -> String {
    let mut cmds: HashMap<char, u32> = HashMap::new();
    for c in input.trim().chars() {
        if let Some(count) = cmds.get_mut(&c) {
            *count += 1;
        } else {
            cmds.insert(c, 1);
        }
    }

    println!("{:?}", cmds);

    let mut loc = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut current = 'r';
    let mut program: String = String::new();
    while cmds.keys().count() != 0 {
        let count = *cmds.get(&current).unwrap();
        for _ in 0..count {
            program.push(current);
        }
        cmds.remove(&current);
        for c in loc.iter().rev() {
            if cmds.contains_key(c) {
                current = *c;
                break;
            }
        }
        let idx = loc.iter().position(|&v| v == current).unwrap();
        loc.rotate_left(idx);
    }

    let mut robot = Robot::default();
    for c in program.trim().chars() {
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
        let input = "rybryb";
        let result = invoke(input);
        assert_eq!(result, "32");
        let input = "vrvbvg";
        let result = invoke(input);
        assert_eq!(result, "33");
        let input = "groovyyoyo";
        let result = invoke(input);
        assert_eq!(result, "55");
        let input = "roygbvroygbvroygbv";
        let result = invoke(input);
        assert_eq!(result, "103");
    }
}
