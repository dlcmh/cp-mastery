use std::io::{self, Read};
use std::str::{FromStr, SplitAsciiWhitespace};

/// Fast whitespace-delimited scanner for competitive programming stdin.
pub struct Scanner<'a> {
    iter: SplitAsciiWhitespace<'a>,
}

impl<'a> Scanner<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            iter: input.split_ascii_whitespace(),
        }
    }

    pub fn next<T: FromStr>(&mut self) -> T {
        self.iter
            .next()
            .expect("Unexpected EOF")
            .parse::<T>()
            .ok()
            .expect("Failed to parse token")
    }
}

/// Reads all of stdin into a String.
pub fn read_stdin() -> String {
    let mut buf = String::new();
    io::stdin()
        .read_to_string(&mut buf)
        .expect("Failed to read stdin");
    buf
}
