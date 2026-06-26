use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2022/01.txt")]
fn invoke(_input: &str) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::invoke;

    #[test]
    fn test_a() {
        let input = "";
        let result = invoke(input);
        assert_eq!(result, "");
    }
}
