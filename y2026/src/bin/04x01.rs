use itertools::{Itertools as _, repeat_n};
use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2026/04.txt")]
fn invoke(input: &str) -> String {
    let items = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut sum: usize = 0;

    for line in input.lines() {
        let max_len = line.len();
        let code = line.chars().collect_vec();

        let pats = (1..=max_len)
            .flat_map(|k| repeat_n(items.iter().copied(), k).multi_cartesian_product());

        for pat in pats {
            if is_valid(&pat, &code) {
                sum += pat.len();
                break;
            }
        }
    }

    sum.to_string()
}

fn is_valid(pat: &[char], code: &[char]) -> bool {
    let mut pat_code: Vec<char> = Vec::new();
    while pat_code.len() < code.len() {
        for ch in pat {
            pat_code.push(*ch);
        }
    }

    // Then perform the check
    for (i, ch) in code.iter().enumerate() {
        if pat_code[i] == *ch || *ch == '?' {
            continue;
        } else {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use itertools::Itertools;

    use crate::is_valid;

    use super::invoke;

    #[test]
    fn test_one() {
        let input = "rgbrgbrgbr";
        let code = input.chars().collect_vec();
        let result = is_valid(&['r', 'g', 'b'], &code);
        println!("{result}");
        assert!(result);
    }

    #[test]
    fn test_two() {
        let input = "?rv";
        let code = input.chars().collect_vec();
        let result = is_valid(&['v', 'r'], &code);
        assert!(result);
    }

    #[test]
    fn test_three() {
        let input = "?rv";
        let result = invoke(input);
        assert_eq!(result, "2");
    }

    #[test]
    fn test_all() {
        let input = "rgbrgbrgbr";
        let result = invoke(input);
        assert_eq!(result, "3");
        // ==
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        let result = invoke(input);
        assert_eq!(result, "16");
    }
}
