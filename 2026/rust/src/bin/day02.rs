use std::io::Read;

const POINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn main() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();

    println!("Part 1: {}", part_one(&input));
    println!("Part 2: {}", part_two(&input));
}

fn part_one(input: &str) -> usize {
    let mut loc = 0;
    let mut moves = 0;
    for c in input.trim().chars() {
        let target = POINTS.iter().position(|&p| p == c).unwrap();
        let mut d = (target + 6 - loc) % 6;
        if d == 0 {
            d = 6;
        }
        moves += d;
        loc = target;
    }
    moves
}

fn part_two(input: &str) -> usize {
    let mut loc = 0;
    let mut moves = 0;
    let mut counts: [usize; 6] = [0, 0, 0, 0, 0, 0];
    for c in input.trim().chars() {
        let i = POINTS.iter().position(|&p| p == c).unwrap();
        counts[i] += 1;
    }
    while counts.iter().any(|&n| n > 0) {
        for back in 0..POINTS.len() {
            let target = (loc + 6 - back) % 6;
            if counts[target] > 0 {
                counts[target] -= 1;
                if back == 0 {
                    moves += 6;
                } else {
                    moves += 6 - back;
                }
                loc = target;
                break;
            }
        }
    }
    moves
}
