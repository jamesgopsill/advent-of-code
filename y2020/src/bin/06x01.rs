use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2020/06.txt")]
fn invoke(input: &str) -> String {
    let groups = input.split("\n\n");
    let mut sum = 0;
    for group in groups {
        let mut count = 0;
        for c in 'a'..='z' {
            if group.contains(c) {
                count += 1;
            }
        }
        sum += count;
    }
    sum.to_string()
}

#[cfg(test)]
mod tests {

    #[test]
    fn test_a() {
        let input = "abc

a
b
c

ab
ac

a
a
a
a

b";
        let result = super::invoke(input);
        assert_eq!(result, "11".to_string())
    }
}
