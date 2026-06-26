use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2020/04.txt")]
fn invoke(input: &str) -> String {
    let passports = input.split("\n\n");
    let mut valid = 0;
    let keys = ["byr:", "iyr:", "eyr:", "hgt:", "hcl:", "ecl:", "pid:"];
    for passport in passports {
        let mut flag = true;
        for key in keys {
            if !passport.contains(key) {
                flag = false;
                break;
            }
        }
        if flag {
            valid += 1;
        }
    }
    valid.to_string()
}

#[cfg(test)]
mod tests {
    use super::invoke;

    #[test]
    fn test_a() {
        let input = "ecl:gry pid:860033327 eyr:2020 hcl:#fffffd
byr:1937 iyr:2017 cid:147 hgt:183cm

iyr:2013 ecl:amb cid:350 eyr:2023 pid:028048884
hcl:#cfa07d byr:1929

hcl:#ae17e1 iyr:2013
eyr:2024
ecl:brn pid:760753108 byr:1931
hgt:179cm

hcl:#cfa07d eyr:2025 pid:166559648
iyr:2011 ecl:brn hgt:59in";
        let result = invoke(input);
        assert_eq!(result, "2");
    }
}
