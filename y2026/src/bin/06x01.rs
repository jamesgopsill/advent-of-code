use std::collections::{HashMap, HashSet};

use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2026/06.txt")]
fn invoke(input: &str) -> String {
    let mut lights: Lights = HashMap::new();
    for line in input.trim().lines() {
        let (id, conns) = line.split_once("-").unwrap();
        let id: u32 = id.parse().unwrap();
        let conns: HashSet<u32> = conns.split(",").map(|v| v.parse().unwrap()).collect();

        if let Some(exists) = lights.get_mut(&id) {
            for c in conns.iter() {
                exists.insert(*c);
            }
        } else {
            lights.insert(id, conns.clone());
        }

        // And connect the other way round.
        for c in conns {
            if let Some(exists) = lights.get_mut(&c) {
                exists.insert(id);
            } else {
                let mut set = HashSet::new();
                set.insert(id);
                lights.insert(c, set);
            }
        }
    }

    // Now, sum the paths to the other lights from each light.
    let n_lights = lights.len();
    let mut light_path_sums: Vec<(u32, usize)> = Vec::new();
    for (id, conns) in lights.iter() {
        let mut visited: HashSet<u32> = HashSet::new();
        visited.insert(*id);
        let mut next: HashSet<u32> = conns.clone();
        let mut travelled: usize = 0;
        while visited.len() < n_lights {
            let mut next_new: HashSet<u32> = HashSet::new();
            for light in next {
                travelled += 1;
                visited.insert(light);
                let conns = lights.get(&light).unwrap();
                for c in conns {
                    if visited.insert(*c) {
                        next_new.insert(*c);
                    }
                }
            }
            next = next_new;
        }
        light_path_sums.push((*id, travelled));
    }

    // Then find the one where we travelled the least.
    light_path_sums.sort_by_key(|a| a.1);

    light_path_sums[0].0.to_string()
}

type Lights = HashMap<u32, HashSet<u32>>;

#[cfg(test)]
mod tests {
    use super::invoke;

    #[test]
    fn test_a() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        let result = invoke(input);
        assert_eq!(result, "6");
    }
}
