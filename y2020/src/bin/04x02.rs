use regex::Regex;
use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2020/04.txt")]
fn invoke(input: &str) -> String {
    let passports = input.split("\n\n");
    let mut valid = 0;
    let keys = ["byr:", "iyr:", "eyr:", "hgt:", "hcl:", "ecl:", "pid:"];
    let re = Regex::new(r"#[0-9a-f]{6}").unwrap();
    for passport in passports {
        let mut flag = true;
        for key in keys {
            if !passport.contains(key) {
                flag = false;
                break;
            }
        }
        if flag {
            // Now parse the values and do the check
            let pairs = passport.split_whitespace();
            let mut valid_values = true;
            for pair in pairs {
                let (left, right) = pair.split_once(":").unwrap();
                match left {
                    "byr" => {
                        if right.len() != 4 {
                            println!("Invalid byr (length): {right}");
                            valid_values = false;
                            break;
                        }
                        let right = right.parse::<u16>().unwrap();
                        if !(1920..=2002).contains(&right) {
                            println!("Invalid byr: {right}");
                            valid_values = false;
                            break;
                        }
                    }
                    "iyr" => {
                        if right.len() != 4 {
                            println!("Invalid iyr (length): {right}");
                            valid_values = false;
                            break;
                        }
                        let right = right.parse::<u16>().unwrap();
                        if !(2010..=2020).contains(&right) {
                            println!("Invalid iyr: {right}");
                            valid_values = false;
                            break;
                        }
                    }
                    "eyr" => {
                        if right.len() != 4 {
                            println!("Invalid eyr (length): {right}");
                            valid_values = false;
                            break;
                        }
                        let right = right.parse::<u16>().unwrap();
                        if !(2020..=2030).contains(&right) {
                            println!("Invalid eyr: {right}");
                            valid_values = false;
                            break;
                        }
                    }
                    "hgt" => {
                        if right.ends_with("cm") {
                            if right.len() != 5 {
                                println!("Invalid hgt (length): {right}");
                                valid_values = false;
                                break;
                            }
                            let height = right.strip_suffix("cm").unwrap().parse::<u32>().unwrap();
                            if !(150..=193).contains(&height) {
                                println!("Invalid hgt: {right}");
                                valid_values = false;
                                break;
                            }
                            continue;
                        }
                        if right.ends_with("in") {
                            if right.len() != 4 {
                                println!("Invalid hgt (length): {right}");
                                valid_values = false;
                                break;
                            }
                            let height = right.strip_suffix("in").unwrap().parse::<u32>().unwrap();
                            if !(59..=76).contains(&height) {
                                println!("Invalid hgt: {right}");
                                valid_values = false;
                                break;
                            }
                            continue;
                        }
                        // Invalid suffix
                        valid_values = false;
                    }
                    "hcl" => {
                        if !re.is_match(right) || right.len() > 7 {
                            println!("Invalid hcl: {right}");
                            valid_values = false;
                            break;
                        }
                    }
                    "ecl" => {
                        let colors = ["amb", "blu", "brn", "gry", "grn", "hzl", "oth"];
                        if !colors.contains(&right) {
                            println!("Invalid ecl: {right}");
                            valid_values = false;
                            break;
                        }
                    }
                    "pid" => {
                        if right.len() != 9 {
                            println!("Invalid pid (Length): {right}");
                            valid_values = false;
                            break;
                        }
                        if right.parse::<u32>().is_err() {
                            println!("Invalid pid (NaN): {right}");
                            valid_values = false;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            if valid_values {
                valid += 1;
            }
        }
    }
    valid.to_string()
}

#[cfg(test)]
mod tests {
    use super::invoke;

    #[test]
    fn test_a() {
        let input = "eyr:1972 cid:100
hcl:#18171d ecl:amb hgt:170 pid:186cm iyr:2018 byr:1926

iyr:2019
hcl:#602927 eyr:1967 hgt:170cm
ecl:grn pid:012533040 byr:1946

hcl:dab227 iyr:2012
ecl:brn hgt:182cm pid:021572410 eyr:2020 byr:1992 cid:277

hgt:59cm ecl:zzz
eyr:2038 hcl:74454a iyr:2023
pid:3556412378 byr:2007";
        let result = invoke(input);
        assert_eq!(result, "0");
    }

    #[test]
    fn test_b() {
        let input = "pid:087499704 hgt:74in ecl:grn iyr:2012 eyr:2030 byr:1980
hcl:#623a2f

eyr:2029 ecl:blu cid:129 byr:1989
iyr:2014 pid:896056539 hcl:#a97842 hgt:165cm

hcl:#888785
hgt:164cm byr:2001 iyr:2015 cid:88
pid:545766238 ecl:hzl
eyr:2022

iyr:2010 hgt:158cm hcl:#b6652a ecl:blu byr:1944 eyr:2021 pid:093154719";
        let result = invoke(input);
        assert_eq!(result, "4");
    }
}
