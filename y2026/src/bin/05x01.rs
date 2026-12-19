use std::collections::HashSet;

use itertools::Itertools;

use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2026/05.txt")]
fn invoke(input: &str) -> String {
    let buttons: Vec<_> = input.split_whitespace().collect();
    println!("Buttons: {:?}", buttons);

    let max_presses = 3;
    // Use `0..=max_n` to include the empty set `[]`, or `1..=max_n` to exclude it
    let button_mcp = (0..=max_presses)
        .flat_map(|k| std::iter::repeat_n(buttons.iter().copied(), k).multi_cartesian_product());

    let mut values: HashSet<u32> = HashSet::new();
    for combination in button_mcp {
        let mut val = 0;
        for press in &combination {
            if press.starts_with("[*") {
                let n: u32 = press[2..press.len() - 1].parse().unwrap();
                val *= n;
                continue;
            }
            if press.starts_with("[/") {
                let n: u32 = press[2..press.len() - 1].parse().unwrap();
                val /= n;
                continue;
            }
            if press.contains("->") {
                let (left, right) = press.split_once("->").unwrap();
                let val_str = val.to_string();
                let val_str = val_str.replace(&left[1..], &right[..right.len() - 1]);
                val = val_str.parse().unwrap();
                continue;
            }
            if *press == "[oct]" {
                let val_str = format!("{:o}", val);
                val = val_str.parse().unwrap();
                continue;
            }
            if *press == "[bksp]" {
                if val < 10 {
                    val = 0
                } else {
                    let val_str = format!("{}", val);
                    val = val_str[..val_str.len() - 1].parse().unwrap();
                }
                continue;
            }
            // [A]
            let n: u32 = press[1..press.len() - 1].parse().unwrap();
            if val == 0 {
                val = n;
            } else {
                let val_str = format!("{}{}", val, n);
                val = val_str.parse().unwrap();
            }
        }
        values.insert(val);
    }

    values.iter().sum::<u32>().to_string()

    //sum.to_string()
}

#[cfg(test)]
mod tests {
    use super::invoke;

    #[test]
    fn test_a() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let result = invoke(input);
        assert_eq!(result, "4268");
    }
}
