use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().lock().read_to_string(&mut input).unwrap();

    let nums: Vec<i64> = input
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();

    let n = nums[0] as usize;
    let mut total: i64 = 0;
    let mut even_count = 0;

    for i in 0..n {
        let x = nums[1 + i];
        total += x;
        if x % 2 == 0 {
            even_count += 1;
        }
    }

    println!("{total} {even_count}");
}
