use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2026/04.txt")]
fn invoke(input: &str) -> String {
    for line in input.lines() {
        let len = line.len();
        let mut pat: String = String::new();
        for ch in line.chars() {
            pat.push(ch);
            let mut code = String::new();
            for _i in 0..=len / pat.len() {
                code.push_str(&pat);
            }
            let line_chars = line.chars();
            let code_chars: Vec<char> = code.chars().collect();

            // TODO: Handle ?
            // More robust pattern check required.

            let mut flag = true;
            for (i, ch) in line_chars.enumerate() {
                if ch != code_chars[i] && code_chars[i] != '?' {
                    flag = false;
                    break;
                }
            }
            if flag {
                println!("Solved: {pat}: {line}");
            } else {
                println!("Failed: {pat}: {line}");
            }
        }
    }
    "0".to_string()
}

#[cfg(test)]
mod tests {
    use super::invoke;

    #[test]
    fn test() {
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
