// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! echo: its arguments, separated by one space and ended by a newline, on
//! standard output, as the echo of POSIX writes them. `-n` first leaves the
//! newline out, as most systems' echo does; nothing else is an option, and
//! no backslash is read as an escape. libc-test functional/spawn starts it
//! by name with posix_spawnp (release row O-R2), its output on a pipe.
//!
//!   echo [-n] [WORD]...

use std::io::Write;

/// The bytes echo writes for these arguments (the name of the program left out).
pub fn render(args: &[String]) -> Vec<u8> {
    let (newline, words) = match args.first() {
        Some(first) if first == "-n" => (false, &args[1..]),
        _ => (true, args),
    };
    let mut out = words.join(" ").into_bytes();
    if newline {
        out.push(b'\n');
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut out = std::io::stdout().lock();
    if out.write_all(&render(&args)).and_then(|()| out.flush()).is_err() {
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests;
