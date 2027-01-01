use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().lock().read_to_string(&mut input).unwrap();
    let s = input.trim();

    let vowel_count = s.chars().filter(|c| "aeiou".contains(*c)).count();
    let reversed: String = s.chars().rev().collect();

    println!("{vowel_count}\n{reversed}");
}
