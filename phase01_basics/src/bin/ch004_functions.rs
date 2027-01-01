use cp_template::{Scanner, read_stdin};
use std::io::{self, BufWriter, Write};

struct RangeStats {
    min_val: i64,
    max_val: i64,
    pos_gcd: i64,
}

fn gcd_i64(mut a: i64, mut b: i64) -> i64 {
    a = a.unsigned_abs() as i64;
    b = b.unsigned_abs() as i64;
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a
}

fn analyze_slice(data: &[i64]) -> RangeStats {
    let mut min_val = data[0];
    let mut max_val = data[0];
    let mut pos_gcd: i64 = 0;

    for &x in data {
        min_val = min_val.min(x);
        max_val = max_val.max(x);
        if x > 0 {
            pos_gcd = gcd_i64(pos_gcd, x);
        }
    }

    RangeStats {
        min_val,
        max_val,
        pos_gcd,
    }
}

fn solve(sc: &mut Scanner, out: &mut impl Write) {
    let n: usize = sc.next();
    let a: Vec<i64> = (0..n).map(|_| sc.next()).collect();

    let stats = analyze_slice(&a);

    #[cfg(debug_assertions)]
    eprintln!(
        "[DBG] min={}, max={}, pos_gcd={}",
        stats.min_val, stats.max_val, stats.pos_gcd
    );

    writeln!(out, "{} {} {}", stats.min_val, stats.max_val, stats.pos_gcd).unwrap();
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
