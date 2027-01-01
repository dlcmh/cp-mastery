use cp_template::{Scanner, read_stdin};
use std::io::{self, BufWriter, Write};

fn solve(sc: &mut Scanner, out: &mut impl Write) {
    let n: usize = sc.next();
    let a: Vec<i64> = (0..n).map(|_| sc.next()).collect();

    // 1. Explicit `for` loop accumulation
    let mut total_sum: i64 = 0;
    for &x in &a {
        total_sum += x;
    }

    // 2. Idiomatic Rust iterator chains (zero-cost abstractions)
    let pos_count = a.iter().filter(|&&x| x > 0).count();
    let even_sum: i64 = a.iter().filter(|&&x| x % 2 == 0).sum();

    #[cfg(debug_assertions)]
    eprintln!("[DBG] total={total_sum}, pos={pos_count}, even={even_sum}");

    writeln!(out, "{total_sum} {pos_count} {even_sum}").unwrap();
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
