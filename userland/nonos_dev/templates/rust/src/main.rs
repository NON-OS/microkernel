//! A NØNOS app: it counts its runs in a file of its own and says how many.

use std::fs;
use std::io::{Error, ErrorKind};

fn runs() -> std::io::Result<u64> {
    match fs::read_to_string("runs") {
        Ok(text) => text.trim().parse().map_err(|e| Error::new(ErrorKind::InvalidData, e)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(0),
        Err(e) => Err(e),
    }
}

fn main() -> std::io::Result<()> {
    let runs = runs()? + 1;
    fs::write("runs", format!("{runs}\n"))?;
    println!("app-name has run {runs} time(s)");
    Ok(())
}
