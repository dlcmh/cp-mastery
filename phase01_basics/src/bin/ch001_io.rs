use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().lock().read_to_string(&mut input).unwrap();

    let nums: Vec<i64> = input
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();

    let t = nums[0] as usize;
    for i in 0..t {
        let a = nums[1 + i * 2];
        let b = nums[2 + i * 2];
        println!("{}", a + b);
    }
}
