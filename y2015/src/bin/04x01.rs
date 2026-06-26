use md5::{Digest, Md5};
use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2015/04.txt")]
fn invoke(input: &str) -> String {
    let mut hasher = Md5::new();
    for i in 0..9_999_999 {
        let secret = format!("{}{}", input.trim(), i);
        hasher.update(secret.as_bytes());
        let result = hasher.finalize_reset();
        let hash = format!("{result:x}");
        if hash.starts_with("00000") {
            println!("{secret} {hash}");
            return i.to_string();
        }
    }
    "0".to_string()
}

#[cfg(test)]
mod tests {
    use super::invoke;

    #[test]
    fn test_a() {
        let result = invoke("abcdef");
        assert_eq!(result, "609043");
    }

    #[test]
    fn test_b() {
        let result = invoke("pqrstuv");
        assert_eq!(result, "1048970");
    }
}
