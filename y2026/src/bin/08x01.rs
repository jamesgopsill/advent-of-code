use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2026/08.txt")]
fn invoke(input: &str) -> String {
    let mut lines = input.trim().lines();
    let seed = lines
        .next()
        .expect("seed line")
        .split_whitespace()
        .last()
        .expect("seed");
    let start: usize = lines
        .next()
        .expect("password start")
        .split_whitespace()
        .last()
        .expect("start")
        .parse()
        .expect("start to be usize");
    let length: usize = lines
        .next()
        .expect("password length")
        .split_whitespace()
        .last()
        .expect("length")
        .parse()
        .expect("length to be usize");

    let mut expanded = seed.to_string();
    let mut n = 0;
    let min_len = start + length;
    while n < 100 {
        n += 1;
        let range = (n - 1..n - 1 + n).rev();
        for i in range {
            let c = expanded.chars().nth(i).expect("char");
            expanded.push(c);
        }
        // check if long enough
        if expanded.len() >= min_len {
            return expanded
                .get(start - 1..start + length - 1)
                .expect("slice")
                .to_string();
        }
    }
    "Whoops".to_string()
}

#[cfg(test)]
mod tests {
    use super::invoke;

    #[test]
    fn test_a() {
        let input = "Seed: abcde
Password start: 60
Password length: 8";
        let result = invoke(input);
        assert_eq!(result, "dceacbed")
    }
}
