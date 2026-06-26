use std::iter::zip;
use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2024/01.txt")]
fn invoke(input: &str) -> String {
    let mut a: Vec<u32> = vec![];
    let mut b: Vec<u32> = vec![];
    for line in input.lines() {
        let mut elements = line.split_whitespace();
        a.push(elements.next().unwrap().parse::<u32>().unwrap());
        b.push(elements.next().unwrap().parse::<u32>().unwrap());
    }
    a.sort();
    b.sort();
    let mut distance = 0;
    for (x, y) in zip(a, b) {
        distance += x.abs_diff(y)
    }
    distance.to_string()
}

#[cfg(test)]
mod tests {
    use super::invoke;

    #[test]
    fn test_a() {
        let result = invoke(
            "3   4
4   3
2   5
1   3
3   9
3   3
",
        );
        assert_eq!(result, "11");
    }
}
