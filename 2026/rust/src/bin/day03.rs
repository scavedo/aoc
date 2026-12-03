use std::io::Read;

const TREE: u8 = b'#';

fn main() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();

    let trees: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();

    println!("Part 1: {}", part_one(&trees));
    println!("Part 2: {}", part_two(&trees));
}

fn part_one(input: &Vec<&[u8]>) -> i64 {
    let mut count = 0;
    for (i, r) in input.iter().enumerate() {
        for (j, c) in r.iter().enumerate() {
            if *c == TREE {
                let mut s = 1;
                while i + s < input.len() && j + s < r.len() {
                    if input[i][j + s] == TREE
                        && input[i + s][j] == TREE
                        && input[i + s][j + s] == TREE
                    {
                        count += 1;
                    }
                    s += 1;
                }
            }
        }
    }
    count
}

fn part_two(input: &Vec<&[u8]>) -> i64 {
    let mut count = 0;
    let rows = input.len() as i64;
    let cols = input[0].len() as i64;
    let is_tree = |r: i64, c: i64| {
        r >= 0 && r < rows && c >= 0 && c < cols && input[r as usize][c as usize] == TREE
    };
    for (i, row) in input.iter().enumerate() {
        for (j, cell) in row.iter().enumerate() {
            if *cell == TREE {
                let (r, c) = (i as i64, j as i64);

                for dr in 0..rows {
                    for dc in 1..cols {
                        if is_tree(r + dr, c + dc)
                            && is_tree(r + dr + dc, c + dc - dr)
                            && is_tree(r + dc, c - dr)
                        {
                            count += 1;
                        }
                    }
                }
            }
        }
    }
    count
}
