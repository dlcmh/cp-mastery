use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().lock().read_to_string(&mut input).unwrap();

    let nums: Vec<i64> = input
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();

    let n = nums[0] as usize;
    let arr = &nums[1..=n];

    let mut total: i64 = 0;
    for i in 0..n {
        total += arr[i];
    }

    println!("{total}");
}
