use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2020/06.txt")]
fn invoke(input: &str) -> String {
    let groups = input.split("\n\n");
    let mut sum = 0;
    for group in groups {
        let group_count = group.lines().count();
        for c in 'a'..='z' {
            let mut answered_yes = 0;
            let individuals = group.lines();
            for i in individuals {
                if i.contains(c) {
                    answered_yes += 1;
                }
            }
            if group_count == answered_yes && group_count > 0 {
                sum += 1;
            }
        }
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
        assert_eq!(result, "6".to_string())
    }
}
