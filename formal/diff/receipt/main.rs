// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify it under
// the terms of the GNU Affero General Public License as published by the Free
// Software Foundation, either version 3 of the License, or (at your option) any
// later version. See <https://www.gnu.org/licenses/>.

//! Host harness over userland/nonos_receipt frame.rs, read.rs, chain.rs,
//! link.rs, consts.rs and error.rs, built unchanged (receipt.rs), with
//! blake3.rs standing for the hash. Each input line is a byte string in hex. It prints
//! `refused`, or the header, each link head and body length, the length of
//! the rest, and L0 to L7. Run.lean prints the same from the Lean model.

use receipt::{chain, frame};
use std::io::BufRead;

fn hex(v: &[u8]) -> String {
    v.iter().map(|b| format!("{:02x}", b)).collect()
}

fn main() {
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let bytes: Vec<u8> = (0..line.len() / 2)
            .map(|i| u8::from_str_radix(&line[2 * i..2 * i + 2], 16).unwrap())
            .collect();
        match frame::split(&bytes) {
            Err(_) => println!("refused"),
            Ok(f) => {
                let links: Vec<String> =
                    f.links.iter().map(|l| format!("{}.{}", hex(l.head), l.body.len())).collect();
                let c = chain::Chain::of(&f);
                let ls: Vec<String> = c.l.iter().map(|x| hex(x)).collect();
                println!("{} {} {} {}", hex(f.header), links.join(","), f.rest.len(), ls.join(","));
            }
        }
    }
}
