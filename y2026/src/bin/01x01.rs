use std::{cmp::Reverse, collections::HashMap};

use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2026/01.txt")]
fn invoke(input: &str) -> String {
    let mut ids: HashMap<u32, u32> = HashMap::new();
    for line in input.lines() {
        let id = line.parse::<u32>().unwrap();
        if let Some(count) = ids.get_mut(&id) {
            *count += 1;
        } else {
            ids.insert(id, 1);
        }
    }
    let mut ids: Vec<_> = ids.into_iter().collect();
    ids.sort_by_key(|a| Reverse(a.1));

    let mut n = 1;
    n *= ids[0].0;
    n *= ids[1].0;
    n *= ids[2].0;

    n.to_string()
}

#[cfg(test)]
mod tests {
    use super::invoke;

    #[test]
    fn test_a() {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        let result = invoke(input);
        assert_eq!(result, "186276");
    }
}
