use std::collections::HashSet;

fn main() {
    let input = include_str!("../../../puzzle_data/2025/08.txt").trim();
    let out = invoke(input);
    println!("{out}");
}

#[derive(Hash, Eq, PartialEq, Debug)]
pub struct Node(i64, i64, i64);

#[derive(Debug)]
pub struct Edge<'a>(&'a Node, &'a Node, u64, u64);

fn invoke(input: &str) -> String {
    // Gather the nodes
    let mut nodes: Vec<Node> = Vec::new();
    for line in input.lines() {
        let mut coords = line.split(",");
        let x: i64 = coords
            .next()
            .expect("should be a val")
            .parse()
            .expect("should be parsable");
        let y: i64 = coords
            .next()
            .expect("should be a val")
            .parse()
            .expect("should be parsable");
        let z: i64 = coords
            .next()
            .expect("should be a val")
            .parse()
            .expect("should be parsable");
        nodes.push(Node(x, y, z));
    }

    // Create the complete edge list.
    let mut edges: Vec<Edge> = Vec::new();
    for (i, u) in nodes.iter().enumerate() {
        for v in nodes[i + 1..].iter() {
            let dist =
                u.0.abs_diff(v.0).pow(2) + u.1.abs_diff(v.1).pow(2) + u.2.abs_diff(u.2).pow(2);
            // let dist = dist.sqrt(); no need as while the diff is wrong the order won't be.
            edges.push(Edge(u, v, dist, 0));
        }
    }

    // Sort the edges by their distance
    edges.sort_by_key(|e| e.2);

    for i in 10..edges.len() {
        let (n, x_mul) = n_groups(&mut edges[..i]);
        println!("{}, {}", n, x_mul);
        if n == 1 {
            return x_mul.to_string();
        }
    }

    panic!("Never Grouped");
}

fn n_groups(edges: &mut [Edge]) -> (u64, u64) {
    // Reset the groupings
    for e in edges.iter_mut() {
        e.3 = 0;
    }
    // Now to loop through and group the edges.
    let mut group = 0;
    let mut nsets: Vec<Vec<&Node>> = Vec::new();
    let mut nset: HashSet<&Node> = HashSet::new();
    let mut x_mul = 0;
    loop {
        let mut grouping = false;
        // Check for an edge that has not been grouped.
        for e in edges.iter_mut() {
            if e.3 == 0 {
                // println!("Grouping on: {e:?}");
                nset.clear();
                group += 1;
                e.3 = group;
                grouping = true;
                nset.insert(e.0);
                nset.insert(e.1);
                break;
            }
        }

        // If we've entered grouping mode.
        if grouping {
            loop {
                let mut finished = true;
                for e in edges.iter_mut() {
                    // println!("Checking; {e:?}");
                    if e.3 == 0 && (nset.contains(e.0) || nset.contains(e.1)) {
                        println!("Adding: {e:?}");
                        finished = false;
                        nset.insert(e.0);
                        nset.insert(e.1);
                        e.3 = group;
                        x_mul = e.0.0 * e.1.0;
                    }
                }
                if finished {
                    let ns: Vec<&Node> = nset.iter().cloned().collect();
                    nsets.push(ns);
                    break;
                }
            }
        } else {
            break;
        }
    }

    (nsets.len() as u64, x_mul as u64)
}

#[cfg(test)]
mod tests {
    use super::invoke;

    #[test]
    fn test_a() {
        let input = "162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689";
        let result = invoke(input);
        assert_eq!(result, "25272");
    }
}
