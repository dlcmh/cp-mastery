use std::io::{self, Read};

fn read_ints() -> Vec<i64> {
    let mut input = String::new();
    io::stdin().lock().read_to_string(&mut input).unwrap();
    input
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect()
}

fn range(arr: &[i64]) -> i64 {
    arr.iter().max().unwrap() - arr.iter().min().unwrap()
}

fn main() {
    let nums = read_ints();
    let n = nums[0] as usize;
    println!("{}", range(&nums[1..=n]));
}
