use cp_template::{Scanner, read_stdin};
use std::io::{self, BufWriter, Write};

fn classify_tier(rating: i64, verified: i32) -> &'static str {
    if rating < 0 {
        "INVALID"
    } else if rating >= 2400 {
        if verified != 0 {
            "GRANDMASTER+"
        } else {
            "GRANDMASTER"
        }
    } else if rating >= 1900 {
        "CANDIDATE"
    } else if rating >= 1200 {
        "SPECIALIST"
    } else {
        "NEWBIE"
    }
}

fn solve(sc: &mut Scanner, out: &mut impl Write) {
    let n: usize = sc.next();

    for i in 0..n {
        let rating: i64 = sc.next();
        let verified: i32 = sc.next();

        let tier = classify_tier(rating, verified);

        #[cfg(debug_assertions)]
        eprintln!("[DBG] i={i}, rating={rating}, verified={verified}, tier={tier}");

        writeln!(out, "{tier}").unwrap();
    }
}

fn main() {
    let input = read_stdin();
    let mut sc = Scanner::new(&input);

    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());

    solve(&mut sc, &mut out);
}
