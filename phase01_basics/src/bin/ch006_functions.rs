use std::io::{self, Read};

fn factorial(n: i32) -> i64 {
    let mut result: i64 = 1;
    for i in 2..=n {
        result *= i as i64;
    }
    result
}

fn main() {
    let mut input = String::new();
    io::stdin().lock().read_to_string(&mut input).unwrap();
    let n: i32 = input.trim().parse().unwrap();

    println!("{}", factorial(n));
}
