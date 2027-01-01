use cp_template::{Scanner, read_stdin};
use std::io::{self, BufWriter, Write};

fn solve(sc: &mut Scanner, out: &mut impl Write) {
    let n: usize = sc.next();
    let a: Vec<i64> = (0..n).map(|_| sc.next()).collect();

    // Standard Rust debug macro (prints to stderr)
    #[cfg(debug_assertions)]
    eprintln!("[DBG] a = {a:?}");

    let total: i64 = a.iter().sum();
    writeln!(out, "{total}").unwrap();
}

fn main() {
    let input = read_stdin();
    let mut sc = Scanner::new(&input);

    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());

    let t: usize = sc.next();
    for _ in 0..t {
        solve(&mut sc, &mut out);
    }
}
