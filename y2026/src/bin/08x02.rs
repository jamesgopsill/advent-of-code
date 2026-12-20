use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2026/08.txt")]
fn invoke(input: &str) -> String {
    todo!()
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
        assert_eq!(result, "edebcaac")
    }
}
