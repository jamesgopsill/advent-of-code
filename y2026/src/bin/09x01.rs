use utils::solve_puzzle;

#[solve_puzzle("puzzle_data/2026/09.txt")]
fn invoke(input: &str) -> String {
    let mut board: Vec<Vec<char>> = Vec::new();

    for line in input.trim().lines() {
        let mut chars: Vec<char> = line.chars().collect();
        chars.insert(0, '#');
        chars.push('#');
        board.push(chars);
    }

    let top_bottom: Vec<char> = vec!['#'; board[0].len()];
    board.push(top_bottom.clone());
    board.insert(0, top_bottom);

    /*
    for line in board.iter() {
        println!("{line:?}");
    }
    */

    let mut updated = true;
    while updated {
        updated = false;
        for row in 1..board[0].len() - 1 {
            for col in 1..board.len() - 1 {
                if board[row][col] == '.' {
                    // todo
                    let (left, right, top, bottom) = get_status(row, col, &board);
                    if let Some(ch) = evalute_kind(left, right, top, bottom) {
                        // println!("{row} {col} -> {left:?} {right:?} {top:?} {bottom:?} -> {ch}");
                        updated = true;
                        board[row][col] = ch;
                    }
                }
            }
        }
    }

    /*
    println!("FINISHED");
    for line in board.iter() {
        println!("{line:?}");
    }
    */

    // Score
    let mut sum: usize = 0;
    for row in 1..board[0].len() - 1 {
        for col in 1..board.len() - 1 {
            let position_factor = 1 + row - 1 + (col - 1) * 1_000;
            match board[row][col] {
                '|' => sum += 2 * position_factor,
                '-' => sum += 3 * position_factor,
                'F' => sum += 5 * position_factor,
                '7' => sum += 7 * position_factor,
                'L' => sum += 11 * position_factor,
                'J' => sum += 13 * position_factor,
                _ => {}
            }
        }
    }

    sum.to_string()
}

#[derive(Debug, Clone, Copy)]
enum Status {
    Obstructed,
    Damaged,
    Connected,
}

fn get_status(row: usize, col: usize, board: &Vec<Vec<char>>) -> (Status, Status, Status, Status) {
    // left
    let left = match board[row][col - 1] {
        '#' => Status::Obstructed,
        '.' => Status::Damaged,
        '-' => Status::Connected,
        '|' => Status::Obstructed,
        'F' => Status::Connected,
        '7' => Status::Obstructed,
        'L' => Status::Connected,
        'J' => Status::Obstructed,
        _ => panic!("Whoops"),
    };
    let right = match board[row][col + 1] {
        '#' => Status::Obstructed,
        '.' => Status::Damaged,
        '-' => Status::Connected,
        '|' => Status::Obstructed,
        'F' => Status::Obstructed,
        '7' => Status::Connected,
        'L' => Status::Obstructed,
        'J' => Status::Connected,
        _ => panic!("Whoops"),
    };
    let top = match board[row - 1][col] {
        '#' => Status::Obstructed,
        '.' => Status::Damaged,
        '-' => Status::Obstructed,
        '|' => Status::Connected,
        'F' => Status::Connected,
        '7' => Status::Connected,
        'L' => Status::Obstructed,
        'J' => Status::Obstructed,
        _ => panic!("Whoops"),
    };
    let bottom = match board[row + 1][col] {
        '#' => Status::Obstructed,
        '.' => Status::Damaged,
        '-' => Status::Obstructed,
        '|' => Status::Connected,
        'F' => Status::Obstructed,
        '7' => Status::Obstructed,
        'L' => Status::Connected,
        'J' => Status::Connected,
        _ => panic!("Whoops"),
    };
    (left, right, top, bottom)
}

fn evalute_kind(left: Status, right: Status, top: Status, bottom: Status) -> Option<char> {
    match (left, right, top, bottom) {
        (
            Status::Obstructed,
            Status::Obstructed,
            Status::Damaged | Status::Connected,
            Status::Connected | Status::Damaged,
        ) => Some('|'),
        (
            Status::Obstructed | Status::Damaged,
            Status::Obstructed | Status::Damaged,
            Status::Connected,
            Status::Connected,
        ) => Some('|'),
        (
            Status::Obstructed,
            Status::Damaged | Status::Connected,
            Status::Obstructed,
            Status::Damaged | Status::Connected,
        ) => Some('F'),
        (
            Status::Obstructed | Status::Damaged,
            Status::Connected,
            Status::Obstructed | Status::Damaged,
            Status::Connected,
        ) => Some('F'),
        (
            Status::Obstructed,
            Status::Damaged | Status::Connected,
            Status::Damaged | Status::Connected,
            Status::Obstructed,
        ) => Some('L'),
        (
            Status::Obstructed | Status::Damaged,
            Status::Connected,
            Status::Connected,
            Status::Obstructed | Status::Damaged,
        ) => Some('L'),
        (
            Status::Damaged | Status::Connected,
            Status::Obstructed,
            Status::Obstructed,
            Status::Damaged | Status::Connected,
        ) => Some('7'),
        (
            Status::Connected,
            Status::Obstructed | Status::Damaged,
            Status::Obstructed | Status::Damaged,
            Status::Connected,
        ) => Some('7'),
        (
            Status::Damaged | Status::Connected,
            Status::Obstructed,
            Status::Damaged | Status::Connected,
            Status::Obstructed,
        ) => Some('J'),
        (
            Status::Connected,
            Status::Obstructed | Status::Damaged,
            Status::Connected,
            Status::Obstructed | Status::Damaged,
        ) => Some('J'),
        (
            Status::Damaged | Status::Connected,
            Status::Damaged | Status::Connected,
            Status::Obstructed,
            Status::Obstructed,
        ) => Some('-'),
        (
            Status::Connected,
            Status::Connected,
            Status::Obstructed | Status::Damaged,
            Status::Obstructed | Status::Damaged,
        ) => Some('-'),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::invoke;

    #[test]
    fn test_a() {
        let input = "...#..
......
F...F.
L..7..
......
...#..";
        let result = invoke(input);
        assert_eq!(result, "290521");
    }
}
