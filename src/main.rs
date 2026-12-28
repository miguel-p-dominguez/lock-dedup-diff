use flate2::read::GzDecoder;
use std::{env, fs::File, io::{BufRead, BufReader}};
fn main() -> std::io::Result<()> {
    let f = File::open(env::args().nth(1).expect("gz path"))?;
    let mut prev = String::new();
    for (i, line) in BufReader::new(GzDecoder::new(f)).lines().enumerate() {
        let cur = line?;
        if cur == prev { continue; }
        if !prev.is_empty() { println!("@@ -{},1 +{},1 @@\n-{}\n+{}", i, i + 1, prev, cur); }
        prev = cur;
    }
    Ok(())
}
#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }
