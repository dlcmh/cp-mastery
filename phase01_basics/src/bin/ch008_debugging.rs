use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().lock().read_to_string(&mut input).unwrap();

    let nums: Vec<i64> = input
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();

    let n = nums[0] as usize;
    // Correct loop bound: 0..n, not 0..=n.
    for i in 0..n {
        println!("{}", nums[1 + i]);
    }
}
