use std::{collections::HashMap, io::Read};

fn main() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();

    println!("Part 1: {}", part_one(&input));
    println!("Part 2: {}", part_two(&input));
}

fn part_one(input: &str) -> i64 {
    let mut totals: HashMap<i64, i64> = HashMap::new();
    input.lines().for_each(|l| {
        let n = l.parse::<i64>().unwrap();
        let total = match totals.get(&n) {
            Some(t) => t + 1,
            None => 0,
        };
        totals.insert(n, total);
    });
    let mut totals_vec: Vec<_> = totals.iter().collect();
    totals_vec.sort_by(|a, b| b.1.cmp(a.1));

    let product: i64 = totals_vec.into_iter().take(3).map(|(k, _v)| k).product();
    product
}

fn part_two(input: &str) -> i64 {
    let mut totals: HashMap<i64, i64> = HashMap::new();
    input.lines().for_each(|l| {
        let n = l.parse::<i64>().unwrap();
        let total = match totals.get(&n) {
            Some(t) => t + 1,
            None => 0,
        };
        totals.insert(n, total);
    });
    let mut totals_vec: Vec<_> = totals.iter().collect();
    totals_vec.sort_by_key(|a| a.1);

    let product: i64 = totals_vec.into_iter().take(3).map(|(k, _v)| k).product();
    product
}
