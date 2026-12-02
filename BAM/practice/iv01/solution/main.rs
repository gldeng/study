// REFERENCE SOLUTION for src/main.rs
use iv01::parse_line;
use std::io::{self, BufRead, BufWriter, Write};

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines().map(|l| l.expect("read error"));
    let n: usize = lines.next().unwrap().trim().parse().unwrap();

    let out = io::stdout();
    let mut out = BufWriter::new(out.lock()); // one syscall at the end, not per line
    for line in lines.take(n) {
        match parse_line(&line).map_err(|e| e.to_string())
            .and_then(|(spec, px)| spec.implied_vol(px).map_err(|e| e.to_string()))
        {
            Ok(iv) => writeln!(out, "{iv:.4}").unwrap(),
            Err(e) => writeln!(out, "ERROR {e}").unwrap(),
        }
    }
}
