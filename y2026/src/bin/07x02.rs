use std::{cell::RefCell, collections::HashMap};

use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2026/07.txt")]
fn invoke(input: &str) -> String {
    let mut instructions: Instructions = Instructions::default();
    instructions.parse_instructions(input);
    println!("Instructions: {}", instructions.instructions.len());
    let (x, y) = instructions.resolve_var("X").unwrap();

    format!("{x},{y}")
}

#[derive(Debug, Clone)]
enum Loc {
    Resolved(i32, i32),
    Diff(i32, i32, String),
    Between(String, String),
}

#[derive(Default)]
struct Instructions {
    instructions: HashMap<String, RefCell<Loc>>,
}

impl Instructions {
    fn parse_instructions(&mut self, input: &str) {
        for line in input.trim().lines() {
            self.parse_instruction(line);
        }
    }

    fn parse_instruction(&mut self, line: &str) {
        let mut elements: Vec<&str> = line.split_whitespace().collect();
        let var = elements.first().unwrap().to_string();
        if elements.contains(&"at") {
            let (x, y) = elements.pop().unwrap().split_once(",").unwrap();
            let x: i32 = x.parse().unwrap();
            let y: i32 = y.parse().unwrap();
            self.instructions
                .insert(var, RefCell::new(Loc::Resolved(x, y)));
            return;
        }
        if elements.contains(&"from") {
            let (x, y) = elements.get(2).unwrap().split_once(",").unwrap();
            let x: i32 = x.parse().unwrap();
            let y: i32 = y.parse().unwrap();
            let from: String = elements.pop().unwrap().to_string();
            self.instructions
                .insert(var, RefCell::new(Loc::Diff(x, y, from)));
            return;
        }
        if elements.contains(&"between") {
            let a = elements.get(3).unwrap().to_string();
            let b = elements.get(5).unwrap().to_string();
            self.instructions
                .insert(var, RefCell::new(Loc::Between(a, b)));
        }
    }

    fn resolve_var(&mut self, var: &str) -> Option<(i32, i32)> {
        for _ in 0..1_000_000 {
            let loc = self.instructions.get(var)?;
            let loc = loc.borrow().clone();
            if let Loc::Resolved(x, y) = loc {
                return Some((x, y));
            }

            let mut something_changed = false;

            // Otherwise do a round of computation.
            for loc in self.instructions.values() {
                let cloc = loc.borrow().clone();
                match cloc {
                    Loc::Resolved(_, _) => {}
                    Loc::Diff(x, y, a) => {
                        if let Some(aloc) = self.instructions.get(&a) {
                            let aloc = aloc.borrow();
                            if let Loc::Resolved(x1, y1) = *aloc {
                                *loc.borrow_mut() = Loc::Resolved(x1 + x, y1 + y);
                                something_changed = true;
                            }
                        }
                    }
                    Loc::Between(a, b) => {
                        let a = self.instructions.get(&a);
                        let b = self.instructions.get(&b);
                        let Some(a) = a else {
                            continue;
                        };
                        let Some(b) = b else {
                            continue;
                        };
                        let a = a.borrow();
                        let b = b.borrow();
                        if let Loc::Resolved(ax, ay) = *a
                            && let Loc::Resolved(bx, by) = *b
                        {
                            let mx = if ax > bx {
                                (ax - bx) / 2 + bx
                            } else {
                                (bx - ax) / 2 + ax
                            };
                            let my = if ay > by {
                                (ay - by) / 2 + by
                            } else {
                                (by - ay) / 2 + ay
                            };
                            *loc.borrow_mut() = Loc::Resolved(mx, my);
                            something_changed = true;
                        }
                    }
                }
            }

            if !something_changed {
                eprintln!("No more changes");
                return None;
            }
        }
        eprintln!("Time Out");
        None
    }
}

#[cfg(test)]
mod tests {
    use super::invoke;

    #[test]
    fn test_a() {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        let result = invoke(input);
        assert_eq!(result, "10185,13797")
    }
}
