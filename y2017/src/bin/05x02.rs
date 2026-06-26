use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2017/05.txt")]
fn invoke(input: &str) -> String {
    let mut jumps: Vec<i32> = input.lines().map(to_i32).collect();
    let n = (jumps.len() - 1) as i32;
    let mut idx: usize = 0;
    let mut steps = 0;

    loop {
        steps += 1;
        let jump = jumps[idx];
        let next_idx = (idx as i32) + jump;
        if next_idx < 0 || next_idx > n {
            break;
        }
        if jump >= 3 {
            jumps[idx] -= 1;
        } else {
            jumps[idx] += 1;
        }
        idx = next_idx as usize;
    }

    steps.to_string()
}

fn to_i32(v: &str) -> i32 {
    v.parse::<i32>().unwrap()
}

#[cfg(test)]
mod tests {
    use super::invoke;

    #[test]
    fn test_a() {
        let input = "0
3
0
1
-3";
        let result = invoke(input);
        assert_eq!(result, "10");
    }
}
